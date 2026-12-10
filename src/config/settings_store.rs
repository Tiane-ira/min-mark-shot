//! 【应用设置】【统一写入】通过字段路径更新 JSON 和 TOML，保留注释、未知键与原子事务

use serde_json::Value;
use std::{io, path::Path};

/// 【应用设置】【字段读取】按 dotted 从 root 读取任意层级字段，缺失时返回空值
pub fn value<'a>(root: &'a Value, dotted: &str) -> &'a Value {
    dotted
        .split('.')
        .fold(root, |value, key| value.get(key).unwrap_or(&Value::Null))
}

/// 【应用设置】【来源读取】按 path 返回未经默认值填充的文档，缺失时返回空对象，不写文件
pub fn source(path: &Path) -> io::Result<Value> {
    match super::persistence::read(path) {
        Ok(text) => super::document::root(path, &text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(serde_json::json!({})),
        Err(error) => Err(error),
    }
}

/// 【应用设置】【显式来源】按 root、path 返回该字段是否在原配置或兼容路径中存在
pub fn explicit(root: &Value, path: &str) -> bool {
    let keys = path_in(root, path, true);
    !keys
        .iter()
        .fold(root, |value, key| value.get(key).unwrap_or(&Value::Null))
        .is_null()
}

/// 【应用设置】【规范键名】将 key 转换为下划线形式，返回稳定存储名
pub fn snake(key: &str) -> String {
    key.chars()
        .flat_map(|character| {
            if character.is_ascii_uppercase() {
                vec!['_', character.to_ascii_lowercase()]
            } else {
                vec![character]
            }
        })
        .collect()
}

/// 【应用设置】【旧键兼容】按 key 返回已支持的旧别名，供两种文档格式共用
fn alias(key: &str) -> String {
    let mut uppercase = false;
    key.chars()
        .filter_map(|character| {
            if character == '_' {
                uppercase = true;
                None
            } else if uppercase {
                uppercase = false;
                Some(character.to_ascii_uppercase())
            } else {
                Some(character)
            }
        })
        .collect()
}

/// 【应用设置】【文档路径】按 root、path 返回规范配置路径
fn path_in(_root: &Value, path: &str, _json: bool) -> Vec<String> {
    path.split('.').map(snake).collect()
}

/// 【应用设置】【JSON 修改】沿 keys 更新 root 的 value，空值表示恢复继承，返回类型错误
fn set_json(root: &mut Value, keys: &[String], value: &Value) -> io::Result<()> {
    let (key, tail) = keys
        .split_first()
        .ok_or_else(|| io::Error::other("empty setting path"))?;
    if root.is_boolean() {
        *root = serde_json::json!({"enabled": root.clone()});
    } else if root.is_null() {
        *root = serde_json::json!({});
    }
    let table = root
        .as_object_mut()
        .ok_or_else(|| io::Error::other("setting parent must be an object"))?;
    if tail.is_empty() {
        if value.is_null() {
            table.remove(key);
        } else {
            table.insert(key.clone(), value.clone());
        }
        let alternate = if key.contains('_') {
            alias(key)
        } else {
            snake(key)
        };
        if alternate != *key {
            table.remove(&alternate);
        }
    } else {
        set_json(
            table.entry(key).or_insert_with(|| serde_json::json!({})),
            tail,
            value,
        )?;
    }
    Ok(())
}

/// 【应用设置】【TOML 转换】将 value 转为同类型 TOML，支持有限浮点、数组和内联对象，返回转换错误
fn toml_value(value: &Value) -> io::Result<toml_edit::Value> {
    match value {
        Value::String(text) => Ok(text.as_str().into()),
        Value::Bool(value) => Ok((*value).into()),
        Value::Number(number) => {
            if let Some(integer) = number.as_i64() {
                Ok(integer.into())
            } else {
                number
                    .as_f64()
                    .filter(|value| value.is_finite())
                    .map(Into::into)
                    .ok_or_else(|| io::Error::other("invalid number"))
            }
        }
        Value::Array(values) => {
            let mut array = toml_edit::Array::new();
            for value in values {
                array.push(toml_value(value)?);
            }
            Ok(array.into())
        }
        Value::Object(values) => {
            let mut table = toml_edit::InlineTable::new();
            for (key, value) in values {
                table.insert(key, toml_value(value)?);
            }
            Ok(table.into())
        }
        Value::Null => Err(io::Error::other("null is only valid for resetting a field")),
    }
}

/// 【应用设置】【TOML 修改】沿 keys 更新 table，保留字段注释，value 为空时删除覆盖
fn set_toml(
    table: &mut dyn toml_edit::TableLike,
    keys: &[String],
    value: &Value,
) -> io::Result<()> {
    let (key, tail) = keys
        .split_first()
        .ok_or_else(|| io::Error::other("empty setting path"))?;
    if tail.is_empty() {
        if value.is_null() {
            table.remove(key);
            let alternate = if key.contains('_') {
                alias(key)
            } else {
                snake(key)
            };
            if alternate != *key {
                table.remove(&alternate);
            }
            return Ok(());
        }
        let mut replacement = toml_value(value)?;
        if let Some(previous) = table.get(key).and_then(toml_edit::Item::as_value) {
            *replacement.decor_mut() = previous.decor().clone();
        }
        table.insert(key, toml_edit::Item::Value(replacement));
        let alternate = if key.contains('_') {
            alias(key)
        } else {
            snake(key)
        };
        if alternate != *key {
            table.remove(&alternate);
        }
    } else {
        let child = table
            .entry(key)
            .or_insert(toml_edit::Item::Table(toml_edit::Table::new()));
        if let Some(enabled) = child.as_bool() {
            let mut replacement = toml_edit::Table::new();
            replacement.insert("enabled", toml_edit::value(enabled));
            *child = toml_edit::Item::Table(replacement);
        }
        let child = child
            .as_table_like_mut()
            .ok_or_else(|| io::Error::other("setting parent must be a table"))?;
        set_toml(child, tail, value)?;
    }
    Ok(())
}

/// 【应用设置】【原子提交】将 changes 中的路径和值共同写入 path，失败保持原文件，返回保存结果
pub fn write(path: &Path, changes: &[(String, Value)]) -> io::Result<()> {
    for (path, value) in changes {
        if !value.is_null()
            && let Some((section, key)) = path.rsplit_once('.')
        {
            super::preferences::validate(section, key, value)?;
        }
    }
    super::persistence::update(path, |text| {
        let mut root = super::document::root(path, text)?;
        let json = super::document::is_json(path, text);
        if !json {
            toml::from_str::<super::Config>(text).map_err(io::Error::other)?;
        }
        let mut changes = changes.to_vec();
        if changes.iter().any(|(path, _)| path == "ui.theme")
            && let Some(colors) = root.get("theme").and_then(Value::as_object)
        {
            for (name, value) in colors {
                if value
                    .as_str()
                    .and_then(crate::theme::Rgba::parse_hex)
                    .is_some_and(|color| super::interface_theme::is_builtin(name, color))
                {
                    changes.push((format!("theme.{name}"), Value::Null));
                }
            }
        }
        let changes: Vec<_> = changes
            .iter()
            .map(|(path, value)| (path_in(&root, path, json), value))
            .collect();
        for (keys, value) in &changes {
            set_json(&mut root, keys, value)?;
        }
        if json {
            let text = serde_json::to_string_pretty(&root).map_err(io::Error::other)? + "\n";
            return Ok((text, ()));
        }
        let mut document = text
            .parse::<toml_edit::DocumentMut>()
            .map_err(io::Error::other)?;
        for (keys, value) in &changes {
            set_toml(document.as_table_mut(), keys, value)?;
        }
        toml::from_str::<super::Config>(&document.to_string()).map_err(io::Error::other)?;
        Ok((document.to_string(), ()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 【应用设置】【保存拒绝】语法损坏时写入返回错误且原文件逐字节保留，修复必须经恢复入口
    #[test]
    fn invalid_document_is_never_partially_overwritten() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.toml");
        let original = "[ui]\nlanguage = \"unfinished\n";
        std::fs::write(&path, original).unwrap();
        assert!(write(&path, &[("ui.theme".into(), "dark".into())]).is_err());
        assert_eq!(std::fs::read_to_string(path).unwrap(), original);
    }

    /// 【应用设置】【嵌套保存回归】无参数，浮点与嵌套配置可往返，保留未知值且支持恢复继承
    #[test]
    fn nested_numbers_preserve_unknown_fields() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.toml");
        std::fs::write(&path, "# keep\n[custom]\nvalue=7\n").unwrap();
        write(&path, &[("pinned.border_width".into(), 1.5.into())]).unwrap();
        let loaded = super::super::preferences::read(&path).unwrap();
        assert_eq!(
            value(&loaded, "pinned.border_width"),
            &serde_json::json!(1.5)
        );
        write(&path, &[("pinned.border_width".into(), Value::Null)]).unwrap();
        let root =
            super::super::document::root(&path, &std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(root["custom"]["value"], 7);
        assert!(value(&root, "pinned.border_width").is_null());
    }
}

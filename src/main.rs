use mlua::{Lua, Value};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

fn call_lua_function(lua: &Lua, func_name: &str, key: &str, value: Option<&str>) -> mlua::Result<(bool, Option<String>, Option<String>)> {
    let globals = lua.globals();
    if let Ok(Some(func)) = globals.get::<_, Option<mlua::Function>>(func_name) {
        let args = (key.to_string(), value.map(|s| s.to_string()));
        let ret: Value = func.call(args)?;

        if let Value::Table(t) = ret {
            let ok: bool = t.get("ok").unwrap_or(false);
            let value: Option<String> = t.get("value").unwrap_or(None);
            let error_msg: Option<String> = t.get("error_msg").unwrap_or(None);
            Ok((ok, value, error_msg))
        } else {
            Ok((true, value.map(|s| s.to_string()), None))
        }
    } else {
        Ok((true, value.map(|s| s.to_string()), None))
    }
}

fn main() -> mlua::Result<()> {
    let lua = Lua::new();
    let lua_code = fs::read_to_string("extensoes.lua").expect("Arquivo extensoes.lua não encontrado");
    lua.load(&lua_code).exec()?;

    let mut db: HashMap<String, String> = HashMap::new();
    println!("Banco de Dados Simples (Rust + Lua)");
    println!("Comandos: ADD <chave> <valor> | GET <chave> | EXIT");

    let stdin = io::stdin();
    loop {
        print!("> ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        stdin.read_line(&mut input).unwrap();
        let input = input.trim();
        
        if input.is_empty() {
            continue;
        }
        if input.eq_ignore_ascii_case("exit") {
            break;
        }

        let parts: Vec<&str> = input.splitn(3, ' ').collect();
        match parts[0].to_uppercase().as_str() {
            "ADD" if parts.len() == 3 => {
                let (key, value) = (parts[1], parts[2]);
                let (ok, new_value, error_msg) = call_lua_function(&lua, "on_add", key, Some(value))?;
                
                if ok {
                    db.insert(key.to_string(), new_value.unwrap_or(value.to_string()));
                    println!("OK");
                } else {
                    eprintln!("Erro: {}", error_msg.unwrap_or_else(|| "Valor inválido".to_string()));
                }
            }
            "GET" if parts.len() == 2 => {
                let key = parts[1];
                if let Some(value) = db.get(key) {
                    let (ok, formatted_value, error_msg) = call_lua_function(&lua, "on_get", key, Some(value))?;
                    if ok {
                        println!("{}", formatted_value.unwrap_or(value.clone()));
                    } else {
                        eprintln!("Erro ao formatar: {}", error_msg.unwrap_or_else(|| "Motivo desconhecido".to_string()));
                    }
                } else {
                    eprintln!("Erro: Chave não encontrada");
                }
            }
            _ => eprintln!("Comando inválido. Use: ADD <chave> <valor> | GET <chave> | EXIT"),
        }
    }

    Ok(())
}
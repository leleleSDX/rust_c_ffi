#![cfg_attr(
	feature = "proto", 
	allow(unused, dead_code)
)]
use mlua::prelude::*;

fn hello(_: &Lua, name: String)
-> LuaResult<()>
{
	println!("hello from rust {}", name);
	Ok(())
}

#[mlua::lua_module]
fn rust_hello(lua: &Lua)
-> LuaResult<LuaTable>
{
	let table = lua.create_table()?;
	table.set(
		"hello",
		lua.create_function(hello)?
	)?;
	Ok(table)
}
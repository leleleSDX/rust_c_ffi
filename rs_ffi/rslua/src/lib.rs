#![cfg_attr(
	feature = "proto", 
	allow(unused, dead_code)
)]
use mlua::prelude::*;
pub mod prelude;
use prelude::{
	base::*,
	format::*,
};

fn hello(name: String)
-> LuaResult<()>
{
	println!("hello from rust {}", name);
	Ok(())
}

fn sum(a: i64, b: i64)
-> LuaResult<i64>
{
	Ok(a + b)
}

#[mlua::lua_module]
fn rust_hello(lua: &Lua)
-> LuaResult<LuaTable>
{
	let table = lua.create_table()?;
	table.set(
		"hello",
		LuaFunction::wrap(hello)
	)?;
	Ok(table)
}

#[mlua::lua_module]
fn rust_math(lua: &Lua)
-> LuaResult<LuaTable>
{
	let table = lua.create_table()?;
	table.set(
		"sum",
		LuaFunction::wrap(sum)
	)?;
	Ok(table)
}
mod tile;
use tile::{
	Tile, TileBody, 
	Vector2i, Vector2f
};
#[mlua::lua_module]
fn rust_tile(lua: &Lua)
-> LuaResult<LuaTable>
{
	let t = lua.create_table()?;
	t.set(
		"tile",
		LuaFunction::wrap_raw(Tile::new)
	)?;
	t.set(
		"v2i",
		LuaFunction::wrap_raw(Vector2i::new)
	)?;
	t.set(
		"v2f",
		LuaFunction::wrap_raw(Vector2f::new)
	)?;
	t.set(
		"tile_body",
		LuaFunction::wrap_raw(TileBody::new)
	)?;
	Ok(t)
}


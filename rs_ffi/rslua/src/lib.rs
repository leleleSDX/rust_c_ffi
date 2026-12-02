#![cfg_attr(
	feature = "proto", 
	allow(unused, dead_code)
)]
use mlua::prelude::*;
mod prelude;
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
#[mlua::lua_module]
fn rust_point(lua: &Lua)
-> LuaResult<LuaTable>
{
	let t = lua.create_table()?;
	t.set(
		"new_point",
		LuaFunction::wrap_raw(Point::new)
	)?;
	Ok(t)
}
use mlua::UserData;
#[derive(
	Debug, Default,
	Clone, Copy,
	Eq, PartialEq,
	Ord, PartialOrd,
	Hash,
	UserData
)]
struct Point
{
	x: i64, 
	y: i64
}
impl Display for Point
{
	fn fmt(&self, f: &mut Fmt<'_>) -> FmtR 
	{
		write!(f, "({}, {})", self.x, self.y)			
	}
}
#[mlua::userdata_impl]
impl Point
{
	#[lua(infallible)]
	fn new(x: i64, y: i64)-> Self
	{
		Self {x, y}
	}
	#[lua(infallible, meta)]
	fn __add(a: &Self, b: &Self)-> Self
	{
		Self {
			x: a.x + b.x,
			y: a.y + b.y,
		}
	}
	#[lua(infallible, meta)]
	fn __eq(a: &Self, b: &Self)-> bool
	{
		a == b
	}
	#[lua(infallible, meta)]
	fn __tostring(&self)-> String
	{
		self.to_string()
	}
	
}
use mlua::{
	UserData,
	FromLua,
};
use crate::prelude::{
	base::*,
	format::*,
};
#[derive(
	Debug, Default,
	Clone, Copy,
	Eq, PartialEq,
	Ord, PartialOrd,
	Hash,
	UserData, FromLua
)]
pub struct Tile
{
	#[lua(get, name = "size")]
	size_i: i64,

}
#[mlua::userdata_impl]
impl Tile
{
	#[lua(infallible)]
	pub const fn new(size_i: i64)-> Self
	{
		Self{
			size_i,
		}
	}
	#[lua(infallible)]
	pub fn to_tile(&self, vf: Vector2f)-> Vector2i
	{
		println!("calling to_tile");
		println!("{}", self);
		println!("{}", vf);
		let size_f 
			= f64::from(
					self.size_i as i32
				);
		let xf = vf.x;
		let yf = vf.y;
		let xi 
			= f64::ceil(xf / size_f) as i64;
		let yi 
			= f64::ceil(yf / size_f) as i64;
		Vector2i::new(xi, yi)
	}
	#[lua(infallible)]
	pub fn to_world(&self, vi: Vector2i)-> Vector2f
	{
		println!("calling to_world");
		println!("{}", self);
		println!("{}", vi);
		let size_f 
			= f64::from(
					self.size_i as i32
				);
		let xi = vi.x as i32;
		let yi = vi.y as i32;
		let xf 
			= f64::from(xi) * size_f;
		let yf 
			= f64::from(yi) * size_f;
		Vector2f::new(xf, yf)
	}
	#[lua(infallible, meta)]
	pub fn __tostring(&self)-> String
	{
		self.to_string()
	}
}
impl Display for Tile
{
	fn fmt(&self, f: &mut Fmt<'_>) -> FmtR
	{
		write!(f, "tile: size({})", self.size_i)
	}
}
#[derive(
	Debug, Default,
	Clone, Copy,
	PartialEq,
	PartialOrd,
	UserData, FromLua
)]
pub struct TileBody
{
	#[lua(get)]
	tile: Tile,
	#[lua(get)]
	vi: Vector2i,
	#[lua(get)]
	vf: Vector2f
}
#[mlua::userdata_impl]
impl TileBody
{
	#[lua(infallible)]
	pub fn new(size: i64, xi: i64, yi: i64)-> Self
	{
		let tile = Tile::new(size);
		let vi = Vector2i::new(xi, yi);
		let vf = tile.to_world(vi);
		Self{tile, vi, vf}
	}
	#[lua(infallible, setter, name = "vi")]
	pub fn set_vi(&mut self, vi: Vector2i)
	{
		let vf = self.tile.to_world(vi);
		self.vi = vi;
		self.vf = vf;
	}
	#[lua(infallible, meta)]
	fn __tostring(&self)-> String
	{
		self.to_string()
	}
}
impl Display for TileBody
{
	fn fmt(&self, f: &mut Fmt<'_>) -> FmtR 
	{
		let tile = self.tile.size_i;			
		let vi = self.vi;
		let vf = self.vf;
		write!(f, "tile: {tile}, vi: {vi}, vf: {vf}")
	}
}
#[derive(
	Debug, Default,
	Clone, Copy,
	Eq, PartialEq,
	Ord, PartialOrd,
	Hash,
	UserData,FromLua
)]
pub struct Vector2i
{
	x: i64,
	y: i64
}
impl Display for Vector2i
{
	fn fmt(&self, f: &mut Fmt<'_>) -> FmtR 
	{
		write!(f, "({}, {})", self.x, self.y)			
	}
}
#[mlua::userdata_impl]
impl Vector2i
{
	#[lua(infallible)]
	pub const fn new(x: i64, y: i64)-> Self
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
#[derive(
	Debug, Default,
	Clone, Copy,
	PartialEq,
	PartialOrd,
	UserData, FromLua
)]
pub struct Vector2f
{
	x: f64,
	y: f64
}
impl Display for Vector2f
{
	fn fmt(&self, f: &mut Fmt<'_>) -> FmtR 
	{
		write!(f, "({}, {})", self.x, self.y)			
	}
}
#[mlua::userdata_impl]
impl Vector2f
{
	#[lua(infallible)]
	pub const fn new(x: f64, y: f64)-> Self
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


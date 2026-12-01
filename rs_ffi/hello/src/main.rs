#![cfg_attr(
	debug_assertions, 
	allow(
		dead_code,
		unused,
	)
)]
use std::{
	marker::{
		PhantomData,
	},
	slice,
	borrow::Cow, 
  ffi::{
    CStr,
		CString,
		c_char,
		c_int,
	}
};
use std::{
	boxed::{
		Box,
	},
	error::{
		Error as StdE,
	},
	result::{
		Result as StdR,
	},
};
type SR<T> = StdR<T, Box<dyn StdE>>;
type SR_ = SR<()>;
const OK_: SR_ = Ok(());
unsafe extern "C"
{
	unsafe fn hello();

	unsafe fn hello_name(name: *const c_char);

	unsafe fn give_back(num: c_int)-> c_int;

	unsafe fn modify_num(num: *mut c_int);
	unsafe fn modify_name(name: *mut c_char)-> *mut c_char;
	fn shorten_str(c_str: *mut c_char);
	fn free_str(c_str: *mut c_char);
  fn give_str(gift: *const c_char)-> *mut c_char;
	fn borrow_slice(s: *const c_int, len: c_int);
	fn make_slice(len: c_int)-> *mut c_int;
	fn free_slice(s: *mut c_int);
}
fn c_shorten_str(text: &str)
{
	//let cs_ptr = c_str.into_raw();
	unsafe {
		shorten_str(text.as_ptr() as *mut c_char);
	}
}
fn c_free_str(text: &str) -> SR_
{
	//let c_str = CString::new(text)?;
	//let raw_c_ctr = c_str.into_raw();
	unsafe {
		free_str(text.as_ptr() as *mut c_char);
		//free_str(c_str.as_ptr() as *mut c_char);
	}
	/*
	let c_str 
	= unsafe {
		CString::from_raw(raw_c_ctr)
	};
	*/
	OK_
}
fn c_hello()
{
	unsafe{
		hello();
	}
}
fn c_hello_name(
	s: &str
)-> SR_
{
	let name
	= CString::new(s)?;
	unsafe{
		hello_name(name.as_ptr());
	};
	OK_
}
fn c_give_back(num: i32)
{
	println!("rust> giving {num} to C");	
	let got_num
	= unsafe{
		give_back(num)
	};
	println!("rust> got back {got_num} from C");
}
fn c_modify_num(mut num: i32)-> i32
{
	let num_ptr
	= &mut num;
	unsafe{
		modify_num(num_ptr);
	};
	return num;
}
fn c_modify_name(
	s: &str
)-> SR<String>
{
	let mut name
	= CString::new(s)?;
	let raw_name
	= unsafe{
		modify_name(name.into_raw())
	};
	let modified
	= unsafe{
		CString::from_raw(raw_name)
	}.into_string()?;
	Ok(modified)
}
fn c_give_str(gift: &str)-> CString
{
	let c_gift
	= CString::new(gift)
		.unwrap_or_default();
	let raw_c_str = unsafe {
		give_str(c_gift.as_ptr())	
	};
	let c_str = unsafe {
		CString::from_raw(raw_c_str)
	};
	c_str
}
fn c_borrow_slice(s: &[i32])
{
	unsafe{
		borrow_slice(s.as_ptr(), s.len() as c_int);
	}
}
fn c_make_slice<'c>(
	c_machine: &CMachine<'c>,
	len: usize
)-> &'c mut [i32]
{
	let data = unsafe {
		make_slice(len as i32)
	};
	if data.is_null()
	{
		println!("null pointer");
		return &mut []
	}
	let s = unsafe {
		slice::from_raw_parts_mut(data, len * 2)
	};
	s
}
fn c_free_slice(s: &mut [i32])
{
	unsafe {
		free_slice(s.as_mut_ptr());
	}
}
#[derive(Debug)]
struct CMachine<'c>(PhantomData<&'c ()>);
impl<'c> CMachine<'c>
{
	fn new()-> Self
	{
		Self(PhantomData)
	}
}
const LEN: usize = 20;
fn main()-> SR_
{
	let c_machine = CMachine::new();
	let s = c_make_slice(&c_machine, LEN);
	dbg!(&s);
	c_free_slice(s);
	OK_
}

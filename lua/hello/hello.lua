package.cpath = package.cpath .. ";../../rs_ffi/target/release/liblualib.so"
local rs_hello = require("rust_hello")
rs_hello.hello("lua")
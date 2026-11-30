package.cpath = package.cpath .. ";../../rs_ffi/target/release/liblualib.so"
local rs_hello = require("rust_hello")
rs_hello.hello("lua")
local rs_math = require("rust_math")
print(rs_math.sum(12, 13))
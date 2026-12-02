package.cpath = package.cpath .. ";../../rs_ffi/target/release/librslua.so"
local rs_point = require("rust_point")
local a = rs_point.new_point(12, 12)
local b = rs_point.new_point(1, 2)
local p = a + b
print(p == p)
package.cpath = package.cpath .. ";../../rs_ffi/target/release/librslua.so"
local rs_tile = require("rust_tile")
local tb = rs_tile.tile_body(16, 1, 1)
print(tb)
local some_vi = rs_tile.v2i(2, 2)
tb.vi = some_vi
print(tb)
print(some_vi)

package.cpath = package.cpath .. ";../../rs_ffi/target/release/librslua.so"
local rs_tile = require("rust_tile")
local tile = rs_tile.tile(16)
local pi = rs_tile.v2i(12, 12)
local pf = tile:to_world(pi)
print(pf)

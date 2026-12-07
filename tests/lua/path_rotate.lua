local must_fail = require("modules/assert").must_fail

local function triangle()
  local p = path()
  p:move_to({ x = 0, y = 0 })
  p:line_to({ x = 0, y = 20 })
  p:line_to({ x = 20, y = 0 })
  p:close()
  return p
end

local function inked(p)
  local image = blank({ width = 24, height = 24 })
  image:fill(p, "#000000")
  return image
end

local original = inked(triangle())
assert(original:pixel(5, 5).a == 255, "the body is inked")
assert(original:pixel(15, 15).a == 0, "the far corner is clear")

local quarter = triangle()
quarter:rotate(90)
local quartered = inked(quarter)
assert(quartered:pixel(15, 5).a == 255, "a quarter turn carries the body clockwise")
assert(quartered:pixel(5, 15).a == 0, "the old corner is clear")

local backward = triangle()
backward:rotate(-90)
local backwards = inked(backward)
assert(backwards:pixel(5, 15).a == 255, "a negative turn carries the body the other way")
assert(backwards:pixel(15, 5).a == 0, "the old corner is clear")

local half = triangle()
half:rotate(180)
local halved = inked(half)
assert(halved:pixel(15, 15).a == 255, "a half turn carries the body through the center")
assert(halved:pixel(5, 5).a == 0, "the old body is clear")

local full = triangle()
full:rotate(360)
assert(inked(full):pixel(5, 5).a == 255, "a full turn is a no-op")

local idle = triangle()
idle:rotate(0)
assert(inked(idle):pixel(5, 5).a == 255, "a zero turn is a no-op")

local four = triangle()
for _ = 1, 4 do
  four:rotate(90)
end
assert(inked(four):pixel(5, 5).a == 255, "four quarter turns are a no-op")

local extra = triangle()
extra:rotate(450)
assert(inked(extra):pixel(15, 5).a == 255, "an angle past a full turn wraps")

local empty = path()
empty:rotate(90)
assert(inked(empty):pixel(10, 10).a == 0, "an empty path has no ink")

local diagonal = path()
diagonal:move_to({ x = 10, y = 10 })
diagonal:line_to({ x = 10, y = 30 })
diagonal:line_to({ x = 30, y = 10 })
diagonal:close()
diagonal:rotate(45)

local diagonal_ink = blank({ width = 40, height = 40 })
diagonal_ink:fill(diagonal, "#000000")
assert(diagonal_ink:pixel(20, 8).a == 255, "an arbitrary angle inked the apex")
assert(diagonal_ink:pixel(11, 11).a == 0, "an arbitrary angle cleared the old body")

must_fail("must be finite", function()
  triangle():rotate(math.huge)
end)
must_fail("must be finite", function()
  triangle():rotate(0 / 0)
end)

return {
  render = function()
  end,
}
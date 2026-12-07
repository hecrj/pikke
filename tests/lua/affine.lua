local must_fail = require("modules/assert").must_fail

local function square()
  local p = path()
  p:move_to({ x = 0, y = 0 })
  p:line_to({ x = 10, y = 0 })
  p:line_to({ x = 10, y = 10 })
  p:line_to({ x = 0, y = 10 })
  p:close()
  return p
end

local function inked(p, width, height)
  local image = blank({ width = width, height = height })
  image:fill(p, "#000000")
  return image
end

local moved = inked(affine.translate(10, 0) * square(), 24, 24)
assert(moved:pixel(15, 5).a == 255, "translate shifts the square right by ten")
assert(moved:pixel(5, 5).a == 0, "the original position is clear")

local scaled = inked(affine.scale(2) * square(), 24, 24)
assert(scaled:pixel(15, 15).a == 255, "scale doubles the square about the origin")
assert(scaled:pixel(5, 5).a == 255, "the corner at the origin stays put")

local above = path()
above:move_to({ x = 0, y = -10 })
above:line_to({ x = 10, y = -10 })
above:line_to({ x = 10, y = 0 })
above:line_to({ x = 0, y = 0 })
above:close()

local turned = inked(affine.rotate(90) * above, 24, 24)
assert(turned:pixel(5, 5).a == 255, "a quarter turn carries the square onto the canvas")
assert(turned:pixel(15, 5).a == 0, "the square stops at ten")

local composed = inked(affine.scale(2) * affine.translate(5, 0) * square(), 32, 24)
assert(composed:pixel(28, 10).a == 255, "the scale doubles the translate")
assert(composed:pixel(5, 10).a == 0, "the square starts at ten, not five")

must_fail("must be finite", function()
  affine.translate(math.huge, 0)
end)
must_fail("must be finite", function()
  affine.scale(0 / 0)
end)
must_fail("must be an", function()
  local _ = affine.translate(1, 1) * 5
end)

return {
  render = function()
  end,
}
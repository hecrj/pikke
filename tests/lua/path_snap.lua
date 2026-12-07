local must_fail = require("modules/assert").must_fail

local function fractional_triangle()
  local p = path()
  p:move_to({ x = 0.4, y = 0.4 })
  p:line_to({ x = 0.4, y = 10.4 })
  p:line_to({ x = 10.4, y = 0.4 })
  p:close()
  return p
end

local function inked(p)
  local image = blank({ width = 24, height = 24 })
  image:fill(p, "#000000")
  return image
end

local all = rectangle({ size = { 24, 24 } })

local doubled = inked(fractional_triangle():snap(2))
local reference = path()
reference:move_to({ x = 1, y = 1 })
reference:line_to({ x = 1, y = 21 })
reference:line_to({ x = 21, y = 1 })
reference:close()

assert(
  doubled:coverage_in(all) == inked(reference):coverage_in(all),
  "snap(2) scales by two and rounds onto the grid"
)
assert(doubled:pixel(5, 5).a == 255, "the doubled body is inked")

must_fail("must be a positive number", function()
  fractional_triangle():snap(0)
end)
must_fail("must be a positive number", function()
  fractional_triangle():snap(-2)
end)
must_fail("must be a positive number", function()
  fractional_triangle():snap(math.huge)
end)

return {
  render = function()
  end,
}
local must_fail = require("modules/assert").must_fail

local output = blank({ width = 21, height = 21 })

local dot = circle({ radius = 10, center = point({ x = 10, y = 10 }) })
output:fill(dot, "#000000")

assert(output:pixel(10, 10).a == 255, "the center is filled")
assert(output:pixel(10, 1).a == 255, "the top is filled")
assert(output:pixel(1, 10).a == 255, "the left is filled")
assert(output:pixel(0, 10).a > 0, "the left edge antialiases")
assert(output:pixel(19, 10).a > 0, "the right edge antialiases")
assert(output:pixel(0, 0).a == 0, "the far corner is clear")
assert(output:pixel(20, 20).a == 0, "the far corner is clear")

must_fail("circle: 'radius' must be a non%-negative number", function()
  circle({ radius = -1, center = point({ x = 10, y = 10 }) })
end)

must_fail("a point must be a", function()
  circle({ radius = 1, center = 42 })
end)

return {
  render = function()
    yield(output)
  end,
}

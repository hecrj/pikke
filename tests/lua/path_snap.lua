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
	local image = blank({ width = 12, height = 12 })
	image:fill(p, "#000000")
	return image
end

local all = rectangle({ size = { 12, 12 } })

local snapped = inked(fractional_triangle():snap(2))
local reference = path()
reference:move_to({ x = 0.5, y = 0.5 })
reference:line_to({ x = 0.5, y = 10.5 })
reference:line_to({ x = 10.5, y = 0.5 })
reference:close()

assert(
	snapped:coverage_in(all) == inked(reference):coverage_in(all),
	"snap(2) scales by two, rounds onto the grid, then produces logical coordinates"
)
assert(snapped:pixel(4, 4).a == 255, "the snapped body is inked")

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
	render = function() end,
}

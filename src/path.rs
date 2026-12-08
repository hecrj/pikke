use std::sync::Arc;

use mlua::{Lua, Result, Table, UserData, UserDataFields, UserDataMethods, Value};
use skrifa::outline::OutlinePen;
use vello_cpu::kurbo::{Affine, BezPath, Circle, PathEl, Rect, Shape};

use crate::lua;
use crate::{Point, Scale};

const TESSELLATION_TOLERANCE: f64 = 0.1;

#[derive(Clone, Debug, Default)]
pub struct Path {
    raw: Arc<BezPath>,
}

impl Path {
    pub fn new() -> Path {
        Path {
            raw: Arc::new(BezPath::new()),
        }
    }

    pub(crate) fn from_raw(raw: BezPath) -> Path {
        Path { raw: Arc::new(raw) }
    }

    pub fn circle(center: Point, radius: f32) -> Path {
        let circle = Circle::new((center.x as f64, center.y as f64), radius as f64);

        Path {
            raw: Arc::new(circle.to_path(TESSELLATION_TOLERANCE)),
        }
    }

    pub fn move_to(&mut self, x: f32, y: f32) {
        let raw = Arc::make_mut(&mut self.raw);
        raw.move_to((x as f64, y as f64));
    }

    pub fn line_to(&mut self, x: f32, y: f32) {
        let raw = Arc::make_mut(&mut self.raw);
        raw.line_to((x as f64, y as f64));
    }

    pub fn close(&mut self) {
        let raw = Arc::make_mut(&mut self.raw);
        raw.close_path();
    }

    pub fn translate(&mut self, x: f32, y: f32) {
        let raw = Arc::make_mut(&mut self.raw);
        raw.apply_affine(Affine::translate((x as f64, y as f64)));
    }

    pub fn rotate(&mut self, angle: f32) {
        if self.raw.elements().is_empty() {
            return;
        }

        let raw = Arc::make_mut(&mut self.raw);
        let bounds = raw.bounding_box();
        let center_x = (bounds.x0 + bounds.x1) / 2.0;
        let center_y = (bounds.y0 + bounds.y1) / 2.0;

        let radians = (angle as f64).to_radians();
        let cos = radians.cos();
        let sin = radians.sin();

        raw.apply_affine(Affine::new([
            cos,
            sin,
            -sin,
            cos,
            center_x * (1.0 - cos) + sin * center_y,
            center_y * (1.0 - cos) - sin * center_x,
        ]));
    }

    pub fn snap(&self, scale: Scale) -> Self {
        let mut path = BezPath::clone(&self.raw);

        for element in path.elements_mut() {
            match element {
                PathEl::MoveTo(point) | PathEl::LineTo(point) => {
                    *point = (*point * scale).round() / scale;
                }
                PathEl::QuadTo(a, b) => {
                    *a = (*a * scale).round() / scale;
                    *b = (*b * scale).round() / scale;
                }
                PathEl::CurveTo(a, b, c) => {
                    *a = (*a * scale).round() / scale;
                    *b = (*b * scale).round() / scale;
                    *c = (*c * scale).round() / scale;
                }
                PathEl::ClosePath => {}
            }
        }

        Self {
            raw: Arc::new(path),
        }
    }

    pub(crate) fn bounds(&self) -> Rect {
        self.raw.bounding_box()
    }
}

impl AsRef<BezPath> for Path {
    fn as_ref(&self) -> &BezPath {
        &self.raw
    }
}

pub(crate) struct PathPen {
    pub(crate) path: BezPath,
}

impl PathPen {
    pub(crate) fn new() -> PathPen {
        PathPen {
            path: BezPath::new(),
        }
    }
}

impl OutlinePen for PathPen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to((x as f64, y as f64));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to((x as f64, y as f64));
    }

    fn quad_to(&mut self, control_x: f32, control_y: f32, x: f32, y: f32) {
        self.path
            .quad_to((control_x as f64, control_y as f64), (x as f64, y as f64));
    }

    fn curve_to(
        &mut self,
        control_x: f32,
        control_y: f32,
        control1_x: f32,
        control1_y: f32,
        x: f32,
        y: f32,
    ) {
        self.path.curve_to(
            (control_x as f64, control_y as f64),
            (control1_x as f64, control1_y as f64),
            (x as f64, y as f64),
        );
    }

    fn close(&mut self) {
        self.path.close_path();
    }
}

impl UserData for Path {
    fn add_fields<F: UserDataFields<Path>>(fields: &mut F) {
        fields.add_meta_field("__name", "Path");
    }

    fn add_methods<M: UserDataMethods<Path>>(methods: &mut M) {
        methods.add_method_mut("move_to", |_lua, this, point: Table| -> mlua::Result<()> {
            let x: Option<f32> = point.get("x")?;
            let y: Option<f32> = point.get("y")?;

            this.move_to(x.unwrap_or(0.0), y.unwrap_or(0.0));

            Ok(())
        });

        methods.add_method_mut("line_to", |_lua, this, point: Table| -> mlua::Result<()> {
            let x: Option<f32> = point.get("x")?;
            let y: Option<f32> = point.get("y")?;

            this.line_to(x.unwrap_or(0.0), y.unwrap_or(0.0));

            Ok(())
        });

        methods.add_method_mut("close", |_lua, this, (): ()| -> mlua::Result<()> {
            this.close();

            Ok(())
        });

        methods.add_method_mut(
            "translate",
            |_lua, this, offset: Table| -> mlua::Result<()> {
                let number = |name: &str, value: Option<Value>| -> mlua::Result<f32> {
                    match value {
                        None => Ok(0.0),
                        Some(Value::Number(value)) => Ok(value as f32),
                        Some(Value::Integer(value)) => Ok(value as f32),
                        Some(_) => Err(mlua::Error::RuntimeError(format!(
                            "translate: '{name}' is not a number"
                        ))),
                    }
                };

                let dx = number("x", offset.get("x")?)?;
                let dy = number("y", offset.get("y")?)?;

                if !dx.is_finite() {
                    return Err(mlua::Error::RuntimeError(
                        "translate: 'x' must be finite".to_owned(),
                    ));
                }

                if !dy.is_finite() {
                    return Err(mlua::Error::RuntimeError(
                        "translate: 'y' must be finite".to_owned(),
                    ));
                }

                this.translate(dx, dy);

                Ok(())
            },
        );

        methods.add_method_mut("rotate", |_lua, this, angle: f32| -> mlua::Result<()> {
            if !angle.is_finite() {
                return Err(mlua::Error::RuntimeError(
                    "rotate: 'angle' must be finite".to_owned(),
                ));
            }

            this.rotate(angle);
            Ok(())
        });

        methods.add_method("snap", |_lua, this, scale: f32| -> mlua::Result<Path> {
            if scale <= 0.0 || !scale.is_finite() {
                return Err(mlua::Error::RuntimeError(
                    "snap: 'scale' must be a positive number".to_owned(),
                ));
            }

            Ok(this.snap(Scale::from(scale)))
        });
    }
}

pub fn install(lua: &Lua, env: &Table) -> crate::Result<()> {
    env.set(
        "path",
        lua.create_function(|_lua, (): ()| -> Result<Path> { Ok(Path::new()) })?,
    )?;

    env.set(
        "circle",
        lua.create_function(|_lua, opts: Table| -> Result<Path> {
            let radius = lua::number("circle", "radius", opts.get("radius")?)?;

            if radius < 0.0 {
                return Err(mlua::Error::RuntimeError(
                    "circle: 'radius' must be a non-negative number".to_owned(),
                ));
            }

            let center = lua::point("circle", opts.get("center")?)?;

            Ok(Path::circle(center, radius))
        })?,
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use vello_cpu::kurbo::{PathEl, Point};

    use super::Path;

    #[test]
    fn the_path_records_its_segments() {
        let mut path = Path::new();
        path.move_to(1.0, 2.0);
        path.line_to(3.0, 4.0);
        path.close();

        assert_eq!(
            path.raw.elements(),
            &[
                PathEl::MoveTo(Point::new(1.0, 2.0)),
                PathEl::LineTo(Point::new(3.0, 4.0)),
                PathEl::ClosePath,
            ]
        );
    }
}

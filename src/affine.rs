use mlua::{AnyUserData, Lua, Table, UserData, UserDataFields, UserDataMethods, Value};
use vello_cpu::kurbo;

use crate::Path;
use crate::lua;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    raw: kurbo::Affine,
}

impl Affine {
    pub fn translate(x: f32, y: f32) -> Self {
        Affine {
            raw: kurbo::Affine::translate((x as f64, y as f64)),
        }
    }

    pub fn scale(scale: f32) -> Self {
        Affine {
            raw: kurbo::Affine::scale(scale as f64),
        }
    }

    pub fn rotate(angle: f32) -> Self {
        Affine {
            raw: kurbo::Affine::rotate((angle as f64).to_radians()),
        }
    }

    pub fn multiply(&self, other: &Affine) -> Affine {
        Affine {
            raw: self.raw * other.raw,
        }
    }

    pub fn transform(&self, path: &Path) -> Path {
        let mut raw = kurbo::BezPath::clone(path.as_ref());
        raw.apply_affine(self.raw);
        Path::from_raw(raw)
    }
}

impl UserData for Affine {
    fn add_fields<F: UserDataFields<Affine>>(fields: &mut F) {
        fields.add_meta_field("__name", "Affine");
    }

    fn add_methods<M: UserDataMethods<Affine>>(methods: &mut M) {
        methods.add_meta_method(
            "__mul",
            |lua, this, other: Value| -> mlua::Result<AnyUserData> {
                if let Some(affine) = other
                    .as_userdata()
                    .and_then(|data| data.borrow::<Affine>().ok())
                {
                    return lua.create_userdata(this.multiply(&affine));
                }

                if let Some(path) = other
                    .as_userdata()
                    .and_then(|data| data.borrow::<Path>().ok())
                {
                    return lua.create_userdata(this.transform(&path));
                }

                Err(mlua::Error::RuntimeError(format!(
                    "Affine: the other operand must be an `Affine` or a `Path` (was {})",
                    other.type_name()
                )))
            },
        );
    }
}

pub fn install(lua: &Lua, env: &Table) -> crate::Result<()> {
    let affine = lua.create_table()?;

    affine.set(
        "translate",
        lua.create_function(|_lua, (x, y): (Value, Value)| -> mlua::Result<Affine> {
            let x = lua::number("translate", "x", Some(x))?;
            let y = lua::number("translate", "y", Some(y))?;
            Ok(Affine::translate(x, y))
        })?,
    )?;

    affine.set(
        "scale",
        lua.create_function(|_lua, scale: Value| -> mlua::Result<Affine> {
            let scale = lua::number("scale", "scale", Some(scale))?;
            Ok(Affine::scale(scale))
        })?,
    )?;

    affine.set(
        "rotate",
        lua.create_function(|_lua, angle: Value| -> mlua::Result<Affine> {
            let angle = lua::number("rotate", "angle", Some(angle))?;
            Ok(Affine::rotate(angle))
        })?,
    )?;

    env.set("affine", affine)?;

    Ok(())
}

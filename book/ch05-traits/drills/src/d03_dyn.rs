//! # Drill 3: trait objects (`dyn Trait`)
//!
//! Generics give you *one* concrete type per use: a `Vec<T>` holds only Ts.
//! A ship's fitted modules are a *mix*: shields, engines, cargo pods. For a
//! collection of different types behind one trait, you need a trait object:
//! `Box<dyn Module>`, `&dyn Module`.
//!
//! | | `impl Trait` / `<T: Trait>` | `dyn Trait` |
//! |-|-----------------------------|-------------|
//! | dispatch | static: the call is resolved at compile time and can be inlined | dynamic: a vtable lookup at runtime |
//! | one collection, many types | no | yes |
//! | size known at compile time | yes | no, so it must sit behind a pointer (`Box`, `&`, `Rc`) |
//! | Java/Go equivalent | none really (C++ templates) | every Java interface call; every Go interface value |
//!
//! Run: `cargo test -p ch05-drills --test d03_dyn`

/// A ship module.
pub trait Module {
    fn name(&self) -> &str;
    /// Power drawn per tick, in megawatts.
    fn power_draw(&self) -> u32;
    /// Called every tick. Most modules do nothing. Override to react.
    fn tick(&mut self) {}
}

/// Name `"shield"`. Draws `10 * level` MW.
pub struct Shield {
    pub level: u32,
}

/// Name `"engine"`. Draws 25 MW while `running`, 0 when stopped.
pub struct Engine {
    pub running: bool,
}

/// Name `"solar panel"`. Each `tick` adds 1 to `ticks_in_sun`. It's warming
/// up: it draws `5 - ticks_in_sun` MW, and never less than 0.
pub struct SolarPanel {
    pub ticks_in_sun: u32,
}

impl Module for Shield {
    fn name(&self) -> &str {
        todo!()
    }
    fn power_draw(&self) -> u32 {
        todo!()
    }
}

impl Module for Engine {
    fn name(&self) -> &str {
        todo!()
    }
    fn power_draw(&self) -> u32 {
        todo!()
    }
}

impl Module for SolarPanel {
    fn name(&self) -> &str {
        todo!()
    }
    fn power_draw(&self) -> u32 {
        todo!()
    }
    // Override `tick` here.
}

/// A ship with a mixed list of modules. `Box<dyn Module>` owns a value of
/// *some* type implementing `Module`, and the type is forgotten.
#[derive(Default)]
pub struct Hull {
    pub modules: Vec<Box<dyn Module>>,
}

impl Hull {
    /// Takes any module by value and boxes it. `impl Module + 'static`
    /// means "some type that implements Module and doesn't borrow anything
    /// short-lived". `Box<dyn Module>` requires that, because the box can
    /// live arbitrarily long.
    pub fn fit(&mut self, module: impl Module + 'static) {
        todo!()
    }

    pub fn total_power(&self) -> u32 {
        todo!()
    }

    /// Names in fitting order.
    pub fn module_names(&self) -> Vec<&str> {
        todo!()
    }

    /// Tick every module.
    pub fn tick(&mut self) {
        todo!()
    }
}

/// `&dyn Module` works without a Box: a borrowed trait object.
/// Format: `"<name> (<draw> MW)"`.
pub fn describe(module: &dyn Module) -> String {
    todo!()
}

/// The generic version only accepts slices of *one* type. Compare with
/// `Hull::total_power`, and see the test for what that rules out.
pub fn total_power_of<M: Module>(modules: &[M]) -> u32 {
    todo!()
}

//! # Drill 3: trait objects (reference solution)

pub trait Module {
    fn name(&self) -> &str;
    fn power_draw(&self) -> u32;
    fn tick(&mut self) {}
}

pub struct Shield {
    pub level: u32,
}

pub struct Engine {
    pub running: bool,
}

pub struct SolarPanel {
    pub ticks_in_sun: u32,
}

// A string literal is `&'static str`, which coerces to the `&str` the
// signature asks for (borrowed from self, by elision).
impl Module for Shield {
    fn name(&self) -> &str {
        "shield"
    }
    fn power_draw(&self) -> u32 {
        10 * self.level
    }
}

impl Module for Engine {
    fn name(&self) -> &str {
        "engine"
    }
    fn power_draw(&self) -> u32 {
        if self.running { 25 } else { 0 }
    }
}

impl Module for SolarPanel {
    fn name(&self) -> &str {
        "solar panel"
    }
    fn power_draw(&self) -> u32 {
        5u32.saturating_sub(self.ticks_in_sun)
    }
    fn tick(&mut self) {
        self.ticks_in_sun += 1;
    }
}

#[derive(Default)]
pub struct Hull {
    pub modules: Vec<Box<dyn Module>>,
}

impl Hull {
    // `Box::new(module)` is a `Box<SomeConcreteType>`. Pushing it into a
    // `Vec<Box<dyn Module>>` *coerces* it: the box gains a vtable pointer
    // and the concrete type is forgotten.
    pub fn fit(&mut self, module: impl Module + 'static) {
        self.modules.push(Box::new(module));
    }

    pub fn total_power(&self) -> u32 {
        self.modules.iter().map(|m| m.power_draw()).sum()
    }

    pub fn module_names(&self) -> Vec<&str> {
        self.modules.iter().map(|m| m.name()).collect()
    }

    pub fn tick(&mut self) {
        for module in &mut self.modules {
            module.tick(); // dynamic dispatch through the vtable
        }
    }
}

pub fn describe(module: &dyn Module) -> String {
    format!("{} ({} MW)", module.name(), module.power_draw())
}

pub fn total_power_of<M: Module>(modules: &[M]) -> u32 {
    modules.iter().map(|m| m.power_draw()).sum()
}

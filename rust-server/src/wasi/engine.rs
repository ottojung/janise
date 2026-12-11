use super::{State, deny, fs, io, proc};
use wasmi::{Engine, Error, Linker, Module, Store};

pub fn execute(
    engine: &Engine,
    store: &mut Store<State>,
    wasm: &[u8],
    fuel: u64,
) -> Result<(), Error> {
    store.set_fuel(fuel)?;
    let module = Module::new(engine, wasm)?;
    let mut linker = Linker::new(engine);
    for link in [
        proc::link,
        io::link,
        fs::stat_link,
        fs::open_link,
        fs::dir_link,
        deny::link,
    ] {
        link(&mut linker)?;
    }
    let instance = linker.instantiate_and_start(&mut *store, &module)?;
    let start = instance.get_typed_func::<(), ()>(&*store, "_start")?;
    start.call(&mut *store, ())
}

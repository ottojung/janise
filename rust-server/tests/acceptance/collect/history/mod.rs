mod records;
mod recovery;
use super::{Env, Fake};
use janise::registry::{self, history};

fn events(env: &Env) -> Vec<history::Event> {
    history::read(&registry::open_read_only(&env.paths.registry()).unwrap()).unwrap()
}
fn query(env: &Env, path: &str) -> String {
    let output = env.janise(&["whereis", env.at(path).to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

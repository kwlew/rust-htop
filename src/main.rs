mod api;
mod utils;

fn main() {
    let mut memory = api::memory::MemInfo::new();
    memory.update();
}

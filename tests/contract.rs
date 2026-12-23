use fjell_logging::{Operation::*, Outcome::*, emit};
use std::sync::Mutex;

struct Sink;
static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
impl log::Log for Sink {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }
    fn log(&self, rec: &log::Record<'_>) {
        assert_eq!(rec.target(), "fjell.operations");
        assert_eq!(rec.level(), log::Level::Debug);
        LOG.lock().unwrap().push(rec.args().to_string());
    }
    fn flush(&self) {}
}
#[test]
fn log_only_the_two_labels() {
    log::set_logger(&Sink).unwrap();
    log::set_max_level(log::LevelFilter::Debug);
    for op in [Create, Read, Replace, Remove, Copy] {
        for out in [Requested, Success, NotFound, Duplicate, Conflict, Failed] {
            emit(op, out);
        }
    }
    let entries = LOG.lock().unwrap();
    assert_eq!(entries.len(), 30);
    assert_eq!(entries[3], "operation=create outcome=duplicate");
    assert_eq!(entries[8], "operation=read outcome=not_found");
    assert_eq!(entries[29], "operation=copy outcome=failed");
}

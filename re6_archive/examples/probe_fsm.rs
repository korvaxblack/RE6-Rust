//! Dump an encounter `.fsm` node/process graph (subset of fields).

use re6_archive::fsm::{Fsm, ProcessKind};

fn main() {
    let path = std::env::args().nth(1).expect("usage: probe_fsm <file.fsm>");
    let fsm = Fsm::parse(&std::fs::read(&path).expect("read")).expect("parse");
    println!("owner={:?} initial={:?} nodes={}", fsm.owner_object_name, fsm.root_cluster.initial_state_id, fsm.root_cluster.nodes.len());
    for n in &fsm.root_cluster.nodes {
        println!("node {:?} id={:?} unique={:?} links={:?}", n.name, n.id, n.unique_id,
            n.links.iter().map(|l| (l.name.clone(), l.destination_node_id, l.condition_id)).collect::<Vec<_>>());
        for p in &n.processes {
            let kind = match &p.kind {
                ProcessKind::EnemyAdd(e) => format!("EnemyAdd {e:?}"),
                ProcessKind::EnemyCheck(e) => format!("EnemyCheck action={:?} target={:?} result={:?} targets={:?}", e.action_type, e.target, e.result_number, e.targets),
                ProcessKind::Timer(t) => format!("Timer {t:?}"),
                ProcessKind::Other => "Other".into(),
            };
            println!("  proc container={:?} cat={:?} {kind}", p.container_name, p.category_name);
        }
    }
}

//! Resident Evil 6 encounter `.fsm` files (`rAIFSM`) decoded from XFS containers.
//!
//! The parsed graph retains unknown process parameters as [`crate::xfs::Object`] so
//! that undocumented engine fields are not discarded.

use crate::xfs::{Object, Value, Xfs, XfsError};

pub const FSM_CLASS_HASH: u32 = 0x66B4_5610;
pub const PROCESS_CONTAINER_CATEGORY: &str = "cAIFSMProcessContainer";

#[derive(Debug, Clone)]
pub struct Fsm {
    pub quality: Option<i64>,
    pub owner_object_name: Option<String>,
    pub root_cluster: Cluster,
    /// Engine condition expressions are preserved verbatim; operator values are undocumented.
    pub condition_tree: Option<Object>,
    pub attributes: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct Cluster {
    pub id: Option<i64>,
    pub initial_state_id: Option<i64>,
    pub nodes: Vec<Node>,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub id: Option<i64>,
    pub unique_id: Option<i64>,
    pub owner_id: Option<i64>,
    pub name: Option<String>,
    pub links: Vec<Link>,
    pub processes: Vec<Process>,
    pub sub_cluster: Option<Box<Cluster>>,
}

#[derive(Debug, Clone)]
pub struct Link {
    pub name: Option<String>,
    pub destination_node_id: Option<i64>,
    pub exists_condition: Option<bool>,
    pub condition_id: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct Process {
    pub container_name: Option<String>,
    pub category_name: Option<String>,
    /// Full reflected parameter object, including fields not yet modeled below.
    pub parameters: Option<Object>,
    pub kind: ProcessKind,
}

#[derive(Debug, Clone)]
pub enum ProcessKind {
    EnemyAdd(EnemyAdd),
    EnemyCheck(EnemyCheck),
    Timer(Timer),
    Other,
}

#[derive(Debug, Clone, Default)]
pub struct EnemyAdd {
    pub check_type: Option<i64>,
    pub is_random: Option<bool>,
    pub wait_timer: Option<f32>,
    pub wait_random: Option<f32>,
    pub min_enemy_count: Option<i64>,
    pub add_enemy_count: Option<i64>,
    pub stock_type: Option<i64>,
    pub stock_group: Option<i64>,
    pub remain_enemy_count: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct EnemyCheck {
    pub action_type: Option<i64>,
    pub action_parameter: Option<i64>,
    pub target: Option<i64>,
    pub group_number: Option<i64>,
    pub check_type: Option<i64>,
    pub result_number: Option<i64>,
    pub targets: Vec<EnemyTarget>,
}

#[derive(Debug, Clone, Default)]
pub struct EnemyTarget {
    pub kind: Option<i64>,
    pub number_0: Option<i64>,
    pub number_1: Option<i64>,
    pub dti_id: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct Timer {
    pub action_type: Option<i64>,
    pub timer_type: Option<i64>,
    pub timer_number: Option<i64>,
    pub set_start_time: Option<bool>,
    pub start_time: Option<f32>,
    pub set_end_time: Option<bool>,
    pub end_time: Option<f32>,
}

impl Fsm {
    /// Parse an `.fsm` image, validating that its XFS root is `rAIFSM`.
    pub fn parse(bytes: &[u8]) -> Result<Self, XfsError> {
        let xfs = Xfs::parse(bytes)?;
        if xfs.root.class_hash != FSM_CLASS_HASH {
            return Err(XfsError(format!("not rAIFSM: {:#x}", xfs.root.class_hash)));
        }
        let root = xfs
            .root
            .obj("mpRootCluster")
            .ok_or_else(|| XfsError("rAIFSM missing mpRootCluster".into()))?;
        Ok(Self {
            quality: int(&xfs.root, "mQuality"),
            owner_object_name: xfs.root.str("mOwnerObjectName").map(str::to_owned),
            root_cluster: parse_cluster(root),
            condition_tree: xfs.root.obj("mpConditionTree").cloned(),
            attributes: int(&xfs.root, "mFSMAttribute"),
        })
    }
}

impl Cluster {
    fn parse(object: &Object) -> Self {
        Self {
            id: int(object, "mId"),
            initial_state_id: int(object, "mInitialStateId"),
            nodes: objects(object, "mpNodeList").map(parse_node).collect(),
        }
    }

    pub fn node(&self, id: i64) -> Option<&Node> {
        self.nodes.iter().find(|node| node.id == Some(id))
    }
}

impl Node {
    pub fn process(&self, container_name: &str) -> Option<&Process> {
        self.processes
            .iter()
            .find(|p| p.container_name.as_deref() == Some(container_name))
    }
}

impl Process {
    fn parse(object: &Object) -> Self {
        let container_name = object.str("mContainerName").map(str::to_owned);
        let parameters = object.obj("mpParameter").cloned();
        let kind = match (container_name.as_deref(), parameters.as_ref()) {
            (Some("EnemyAdd"), Some(p)) => ProcessKind::EnemyAdd(EnemyAdd {
                check_type: int(p, "mCheckType"),
                is_random: boolean(p, "mIsRandom"),
                wait_timer: float(p, "mWaitTimer"),
                wait_random: float(p, "mWaitRandom"),
                min_enemy_count: int(p, "mMinEmNum"),
                add_enemy_count: int(p, "mAddEmNum"),
                stock_type: int(p, "mStockType"),
                stock_group: int(p, "mStockGroup"),
                remain_enemy_count: int(p, "mRemainEmNum"),
            }),
            (Some("EnemyCheck"), Some(p)) => ProcessKind::EnemyCheck(EnemyCheck {
                action_type: int(p, "mActType"),
                action_parameter: int(p, "mActPrm"),
                target: int(p, "mTarget"),
                group_number: int(p, "mGroupNo"),
                check_type: int(p, "mChkType"),
                result_number: int(p, "mResultNum"),
                targets: nested_objects(p, &["mList", "mArray", "mpArray"])
                    .map(|o| EnemyTarget {
                        kind: int(o, "mType"),
                        number_0: int(o, "mNo0"),
                        number_1: int(o, "mNo1"),
                        dti_id: int(o, "mDtiId"),
                    })
                    .collect(),
            }),
            (Some("Timer"), Some(p)) => ProcessKind::Timer(Timer {
                action_type: int(p, "mActType"),
                timer_type: int(p, "mTimerType"),
                timer_number: int(p, "mTimerNo"),
                set_start_time: boolean(p, "mSetStartTime"),
                start_time: float(p, "mStartTime"),
                set_end_time: boolean(p, "mSetEndTime"),
                end_time: float(p, "mEndTime"),
            }),
            _ => ProcessKind::Other,
        };
        Self {
            container_name,
            category_name: object.str("mCategoryName").map(str::to_owned),
            parameters,
            kind,
        }
    }
}

fn parse_cluster(object: &Object) -> Cluster {
    Cluster::parse(object)
}

fn parse_node(object: &Object) -> Node {
    Node {
        id: int(object, "mId"),
        unique_id: int(object, "mUniqueId"),
        owner_id: int(object, "mOwnerId"),
        name: object.str("mName").map(str::to_owned),
        links: objects(object, "mpLinkList")
            .map(|link| Link {
                name: link.str("mName").map(str::to_owned),
                destination_node_id: int(link, "mDestinationNodeId"),
                exists_condition: boolean(link, "mExistCondition"),
                condition_id: int(link, "mConditionId"),
            })
            .collect(),
        processes: objects(object, "mpProcessList")
            .map(Process::parse)
            .collect(),
        sub_cluster: object
            .obj("mpSubCluster")
            .map(|c| Box::new(parse_cluster(c))),
    }
}

fn objects<'a>(object: &'a Object, name: &str) -> impl Iterator<Item = &'a Object> {
    object
        .get(name)
        .unwrap_or(&[])
        .iter()
        .filter_map(|value| match value {
            Value::Object(object) => Some(object),
            _ => None,
        })
}

fn nested_objects<'a>(
    object: &'a Object,
    path: &[&'static str],
) -> Box<dyn Iterator<Item = &'a Object> + 'a> {
    let Some((first, rest)) = path.split_first() else {
        return Box::new(std::iter::empty());
    };
    if rest.is_empty() {
        return Box::new(objects(object, first));
    }
    match object.obj(first) {
        Some(child) => nested_objects(child, rest),
        None => Box::new(std::iter::empty()),
    }
}

fn int(object: &Object, name: &str) -> Option<i64> {
    match object.first(name) {
        Some(Value::Int(value)) => Some(*value),
        _ => None,
    }
}
fn float(object: &Object, name: &str) -> Option<f32> {
    match object.first(name) {
        Some(Value::F32(value)) => Some(*value),
        _ => None,
    }
}
fn boolean(object: &Object, name: &str) -> Option<bool> {
    match object.first(name) {
        Some(Value::Bool(value)) => Some(*value),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};

    fn fixture(name: &str) -> Option<Vec<u8>> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name);
        fs::read(path).ok()
    }

    #[test]
    fn parses_emset_enemy_add_and_timer_from_asset() {
        let Some(bytes) = fixture("EmSet1200.fsm") else {
            return;
        };
        let fsm = Fsm::parse(&bytes).unwrap();
        assert_eq!(fsm.quality, Some(2));
        assert_eq!(fsm.owner_object_name.as_deref(), Some("cFSMOrder"));
        assert_eq!(fsm.root_cluster.nodes.len(), 8);
        assert_eq!(fsm.root_cluster.nodes[0].name.as_deref(), Some("init"));
        assert_eq!(
            fsm.root_cluster.nodes[0].links[0].destination_node_id,
            Some(4)
        );

        let node = fsm
            .root_cluster
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("Em_Add5-8"))
            .unwrap();
        let Some(Process {
            kind: ProcessKind::EnemyAdd(add),
            ..
        }) = node.process("EnemyAdd")
        else {
            panic!("EnemyAdd process missing")
        };
        assert_eq!(add.check_type, Some(1));
        assert_eq!(add.is_random, Some(false));
        assert_eq!(add.wait_timer, Some(0.75));
        assert_eq!(add.min_enemy_count, Some(7));
        assert_eq!(add.add_enemy_count, Some(1));
        assert_eq!(add.stock_type, Some(2));
        assert_eq!(add.stock_group, Some(481));
        assert_eq!(add.remain_enemy_count, Some(32));
        let Some(Process {
            kind: ProcessKind::Timer(timer),
            ..
        }) = node.process("Timer")
        else {
            panic!("Timer process missing")
        };
        assert_eq!(timer.timer_number, Some(0));
        assert_eq!(timer.end_time, Some(2.0));
    }

    #[test]
    fn parses_enemy_check_targets_and_unknown_processes_from_assets() {
        let Some(bytes) = fixture("Attack_Control_0-20.fsm") else {
            return;
        };
        let fsm = Fsm::parse(&bytes).unwrap();
        let check = fsm
            .root_cluster
            .nodes
            .iter()
            .flat_map(|n| &n.processes)
            .find_map(|p| match &p.kind {
                ProcessKind::EnemyCheck(check) => Some(check),
                _ => None,
            })
            .unwrap();
        assert_eq!(check.action_type, Some(42));
        assert_eq!(check.target, Some(5));
        assert_eq!(check.result_number, Some(20));
        assert_eq!(check.targets.len(), 55);
        assert_eq!(check.targets[0].number_1, Some(0));

        let Some(bytes) = fixture("em_add_check.fsm") else {
            return;
        };
        let fsm = Fsm::parse(&bytes).unwrap();
        let areas: Vec<_> = fsm
            .root_cluster
            .nodes
            .iter()
            .flat_map(|n| &n.processes)
            .filter(|p| p.container_name.as_deref() == Some("AreaHit"))
            .collect();
        assert_eq!(areas.len(), 3);
        assert!(
            areas
                .iter()
                .all(|p| p.category_name.as_deref() == Some(PROCESS_CONTAINER_CATEGORY))
        );
        assert!(areas.iter().all(|p| matches!(p.kind, ProcessKind::Other)));
        assert!(areas.iter().all(|p| p.parameters.is_some()));
    }

    #[test]
    fn rejects_invalid_xfs_input() {
        assert!(
            Fsm::parse(b"nope")
                .unwrap_err()
                .to_string()
                .contains("bad magic")
        );

        let Some(mut bytes) = fixture("EmSet1200.fsm") else {
            return;
        };
        let definition = 0x18 + u32::from_le_bytes(bytes[0x18..0x1c].try_into().unwrap()) as usize;
        bytes[definition..definition + 4].copy_from_slice(&0u32.to_le_bytes());
        assert!(
            Fsm::parse(&bytes)
                .unwrap_err()
                .to_string()
                .contains("not rAIFSM")
        );
    }
}

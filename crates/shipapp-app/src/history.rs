use shipapp_core::ShipProject;
use std::time::{Duration, Instant};

const MAX_HISTORY_LEN: usize = 50;
const COALESCE_WINDOW: Duration = Duration::from_millis(800);

pub struct UndoHistory {
    undo_stack: Vec<ShipProject>,
    redo_stack: Vec<ShipProject>,
    last_coalesce_key: Option<(String, Instant)>,
}

impl Default for UndoHistory {
    fn default() -> Self {
        Self::new()
    }
}

impl UndoHistory {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_coalesce_key: None,
        }
    }

    /// Push a snapshot for a discrete action (add/delete slide, template apply, layout change).
    pub fn record_discrete(&mut self, before: ShipProject) {
        self.push_undo(before);
        self.redo_stack.clear();
        self.last_coalesce_key = None;
    }

    /// Push a snapshot while coalescing rapid continuous edits (typing, dragging sliders/colors)
    /// with the same `key` inside `COALESCE_WINDOW` into a single undo entry.
    pub fn record_coalesced(&mut self, key: &str, before: ShipProject) {
        let now = Instant::now();
        if let Some((last_key, last_at)) = &self.last_coalesce_key
            && last_key == key
            && now.duration_since(*last_at) <= COALESCE_WINDOW
        {
            self.last_coalesce_key = Some((last_key.clone(), now));
            return;
        }
        self.push_undo(before);
        self.redo_stack.clear();
        self.last_coalesce_key = Some((key.to_string(), now));
    }

    pub fn undo(&mut self, current: ShipProject) -> Option<ShipProject> {
        let prev = self.undo_stack.pop()?;
        self.redo_stack.push(current);
        self.last_coalesce_key = None;
        Some(prev)
    }

    pub fn redo(&mut self, current: ShipProject) -> Option<ShipProject> {
        let next = self.redo_stack.pop()?;
        self.undo_stack.push(current);
        self.last_coalesce_key = None;
        Some(next)
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_coalesce_key = None;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo_stack.len()
    }

    fn push_undo(&mut self, snap: ShipProject) {
        if self.undo_stack.len() >= MAX_HISTORY_LEN {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(snap);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo_named(name: &str) -> ShipProject {
        let mut p = ShipProject::demo_project();
        p.app_name = name.to_string();
        p
    }

    #[test]
    fn discrete_undo_redo_roundtrip() {
        let mut h = UndoHistory::new();
        assert!(!h.can_undo());
        assert!(!h.can_redo());

        h.record_discrete(demo_named("A"));
        h.record_discrete(demo_named("B"));
        assert_eq!(h.undo_len(), 2);

        let cur = h.undo(demo_named("C")).unwrap();
        assert_eq!(cur.app_name, "B");
        assert!(h.can_redo());

        let cur = h.undo(cur).unwrap();
        assert_eq!(cur.app_name, "A");
        assert!(!h.can_undo());

        let cur = h.redo(cur).unwrap();
        assert_eq!(cur.app_name, "B");

        let cur = h.redo(cur).unwrap();
        assert_eq!(cur.app_name, "C");
        assert!(!h.can_redo());
    }

    #[test]
    fn coalesced_edits_group_and_new_edit_clears_redo() {
        let mut h = UndoHistory::new();
        h.record_coalesced("headline", demo_named("Start"));
        h.record_coalesced("headline", demo_named("Mid1"));
        h.record_coalesced("headline", demo_named("Mid2"));
        assert_eq!(h.undo_len(), 1);

        // Different key starts a new entry
        h.record_coalesced("subtitle", demo_named("AfterHead"));
        assert_eq!(h.undo_len(), 2);

        let undone = h.undo(demo_named("Final")).unwrap();
        assert_eq!(undone.app_name, "AfterHead");
        assert!(h.can_redo());

        h.record_discrete(undone);
        assert!(!h.can_redo());
    }

    #[test]
    fn bounded_capacity_drops_oldest() {
        let mut h = UndoHistory::new();
        for i in 0..(MAX_HISTORY_LEN + 15) {
            h.record_discrete(demo_named(&format!("v{i}")));
        }
        assert_eq!(h.undo_len(), MAX_HISTORY_LEN);
        let mut last = demo_named("latest");
        while h.can_undo() {
            last = h.undo(last).unwrap();
        }
        assert_eq!(last.app_name, "v15");
    }
}

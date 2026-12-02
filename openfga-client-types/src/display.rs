use core::fmt;

use crate::{ReadRequestTupleKey, RelationshipCondition, TupleKey};

impl fmt::Display for TupleKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(condition) = &self.condition {
            write!(
                f,
                "({}, {}, {}) with condition {}",
                self.user, self.relation, self.object, condition
            )
        } else {
            write!(f, "({}, {}, {})", self.user, self.relation, self.object)
        }
    }
}

impl fmt::Display for RelationshipCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl fmt::Display for ReadRequestTupleKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {})", self.user, self.relation, self.object)
    }
}

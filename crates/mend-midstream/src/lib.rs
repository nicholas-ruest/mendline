#![forbid(unsafe_code)]
pub const REVISION: &str = "0934fd3b2f92b4abf93d0d56e6d9085a8d4ad92e";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub tick: u32,
    pub target_hash: String,
    pub protected_hash: String,
}
pub fn compare(
    pre: &Snapshot,
    post: &Snapshot,
    delayed: &[Snapshot],
) -> Result<bool, &'static str> {
    if post.tick <= pre.tick || delayed.is_empty() {
        return Err("Midstream comparison requires ordered post and delayed snapshots");
    }
    if delayed.iter().any(|s| s.tick <= post.tick) {
        return Err("delayed snapshot ticks must follow post state");
    }
    Ok(post.target_hash != pre.target_hash
        && post.protected_hash == pre.protected_hash
        && delayed
            .iter()
            .all(|s| s.target_hash == post.target_hash && s.protected_hash == post.protected_hash))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rebreak_fails() {
        let pre = Snapshot {
            tick: 0,
            target_hash: "bad".into(),
            protected_hash: "p".into(),
        };
        let post = Snapshot {
            tick: 1,
            target_hash: "good".into(),
            protected_hash: "p".into(),
        };
        let late = Snapshot {
            tick: 2,
            target_hash: "bad".into(),
            protected_hash: "p".into(),
        };
        assert!(!compare(&pre, &post, &[late]).unwrap())
    }
}

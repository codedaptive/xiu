use crate::block_comment_close::block_comment_close;

pub(super) fn block_comment_end(bytes: &[u8]) -> Option<usize> {
    block_comment_close(bytes, 1).ok()
}

/// Where a task sits in a left-to-right layout: `rank` is the column, `row` the place in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphLayoutSlot {
    pub rank: usize,
    pub row: usize,
}

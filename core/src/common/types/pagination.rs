/// Offset-based pagination for retrieving a page of entities
pub struct Pagination {
    limit: u64,
    page: u64,
}

impl Pagination {
    /// Creates a new [`Pagination`]
    pub const fn new(limit: u64, page: u64) -> Self {
        Pagination { limit, page }
    }

    /// Creates a new [`Pagination`] specifying only the limit (`page = 0`)
    pub const fn new_limit(limit: u64) -> Self {
        Pagination { limit, page: 0 }
    }

    /// Returns the limit of this [`Pagination`]
    pub fn limit(&self) -> u64 {
        self.limit
    }

    /// Returns the page of this [`Pagination`]
    pub fn page(&self) -> u64 {
        self.page
    }

    /// Returns the offset of this [`Pagination`]
    ///
    /// Returning `None` if overflow occurred
    pub fn offset_checked(&self) -> Option<u64> {
        self.limit.checked_mul(self.page)
    }
}

impl Default for Pagination {
    fn default() -> Self {
        Pagination::new_limit(50)
    }
}

/// Keyset pagination using an ordered cursor
///
/// The cursor defines the boundary for the next page. The comparison
/// direction depends on the query's sort order
pub struct CursorPagination<C>
where
    C: Ord,
{
    limit: u64,
    cursor: Option<C>,
}

impl<C> CursorPagination<C>
where
    C: Ord,
{
    /// Creates a new [`CursorPagination`]
    pub fn new(limit: u64, cursor: Option<C>) -> Self {
        Self { limit, cursor }
    }

    /// Returns the limit of this [`CursorPagination`]
    pub fn limit(&self) -> u64 {
        self.limit
    }

    /// Returns a reference to the cursor of this [`CursorPagination`]
    pub fn cursor(&self) -> Option<&C> {
        self.cursor.as_ref()
    }
}

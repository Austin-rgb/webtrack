pub struct Paginated<T>(pub Vec<T>, pub PaginationResponse);

#[derive(Clone)]
pub struct PaginationRequest {
    pub page: u32,
    pub limit: u32,
}

#[derive(Clone)]
pub struct PaginationResponse {
    pages: u32,
    req: PaginationRequest,
}

pub struct PaginationContext {
    previous: Option<PaginationRequest>,
    current: PaginationResponse,
    next: Option<PaginationRequest>,
}

impl PaginationResponse {
    pub fn new(count: u32, req: PaginationRequest) -> Self {
        Self {
            pages: count.div_ceil(req.limit),
            req,
        }
    }
    fn next(&self) -> Option<PaginationRequest> {
        if self.pages / self.req.limit >= self.req.page {
            Some(PaginationRequest {
                page: self.req.page + 1,
                limit: self.req.limit,
            })
        } else {
            None
        }
    }

    fn previous(&self) -> Option<PaginationRequest> {
        if self.req.page > 1 {
            Some(PaginationRequest {
                page: self.req.page - 1,
                limit: self.req.limit,
            })
        } else {
            None
        }
    }
}

impl PaginationContext {
    pub fn new(response: PaginationResponse) -> Self {
        Self {
            previous: response.previous(),
            current: response.clone(),
            next: response.next(),
        }
    }
}

#[macro_export]
macro_rules! paginate {
    ($db:expr, $ret:ty, $pagination:expr, $sql:expr $(, $args:expr )* ) => {{
        // Generate COUNT query
            let lower = $sql.to_lowercase();

    let count_sql = if let Some(from_index) = lower.find(" from ") {
        format!("SELECT COUNT(*) {}", &$sql[from_index..])
    } else {
        panic!("Invalid SQL: no FROM clause found");
    };

// COUNT query (runtime)
        let mut count_query = sqlx::query_scalar::<_, i64>(&count_sql);
        $(
            count_query = count_query.bind($args);
        )*

        let count = count_query
            .fetch_one($db)
            .await?;

        // Paginated query
        let paginated_sql = format!("{} LIMIT ? OFFSET ?", $sql);

        let mut items_query = sqlx::query_as::<_, $ret>(&paginated_sql);
        $(
            items_query = items_query.bind($args);
        )*

        let items = items_query
            .bind($pagination.limit)
            .bind($pagination.page)
            .fetch_all($db)
            .await?;

        Paginated(
            items,
            PaginationResponse::new(count as u32, $pagination),
        )
    }};
}

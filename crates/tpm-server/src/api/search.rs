#[derive(Debug, Clone)]
pub enum FilterOp {
    Eq(String, String),
    Like(String, String),
    Ne(String, String),
}

#[derive(Debug, Clone)]
pub struct SearchFilter {
    pub filters: Vec<FilterOp>,
}

impl FilterOp {
    pub fn value(&self) -> &str {
        match self {
            FilterOp::Eq(_, v) | FilterOp::Like(_, v) | FilterOp::Ne(_, v) => v,
        }
    }
}

impl SearchFilter {
    pub fn parse(search: &str) -> Self {
        let filters = search
            .split(',')
            .filter_map(|part| {
                let part = part.trim();
                if part.is_empty() {
                    return None;
                }

                if let Some((key, value)) = part.split_once("!=") {
                    Some(FilterOp::Ne(key.trim().to_string(), value.trim().to_string()))
                } else if let Some((key, value)) = part.split_once('~') {
                    Some(FilterOp::Like(key.trim().to_string(), value.trim().to_string()))
                } else if let Some((key, value)) = part.split_once('=') {
                    Some(FilterOp::Eq(key.trim().to_string(), value.trim().to_string()))
                } else {
                    None
                }
            })
            .collect();

        Self { filters }
    }

    pub fn is_empty(&self) -> bool {
        self.filters.is_empty()
    }

    pub fn find(&self, key: &str) -> Option<&FilterOp> {
        self.filters.iter().find(|f| match f {
            FilterOp::Eq(k, _) | FilterOp::Like(k, _) | FilterOp::Ne(k, _) => k == key,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty() {
        let filter = SearchFilter::parse("");
        assert!(filter.is_empty());
    }

    #[test]
    fn test_parse_exact_match() {
        let filter = SearchFilter::parse("name=web");
        assert_eq!(filter.filters.len(), 1);
        assert!(matches!(&filter.filters[0], FilterOp::Eq(k, v) if k == "name" && v == "web"));
    }

    #[test]
    fn test_parse_like() {
        let filter = SearchFilter::parse("name~web");
        assert_eq!(filter.filters.len(), 1);
        assert!(matches!(&filter.filters[0], FilterOp::Like(k, v) if k == "name" && v == "web"));
    }

    #[test]
    fn test_parse_not_equal() {
        let filter = SearchFilter::parse("status!=stale");
        assert_eq!(filter.filters.len(), 1);
        assert!(matches!(&filter.filters[0], FilterOp::Ne(k, v) if k == "status" && v == "stale"));
    }

    #[test]
    fn test_parse_multiple() {
        let filter = SearchFilter::parse("name~web,os=rhel8,location!=dc-east");
        assert_eq!(filter.filters.len(), 3);
    }

    #[test]
    fn test_parse_with_spaces() {
        let filter = SearchFilter::parse("name ~ web , os = rhel8");
        assert_eq!(filter.filters.len(), 2);
        assert!(matches!(&filter.filters[0], FilterOp::Like(k, v) if k == "name" && v == "web"));
        assert!(matches!(&filter.filters[1], FilterOp::Eq(k, v) if k == "os" && v == "rhel8"));
    }
}

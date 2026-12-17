//! Median, smallest and largest of a series.

pub fn spread(values: &mut [f64], unit: &str) -> String {
    values.sort_by(f64::total_cmp);
    let (Some(smallest), Some(largest)) = (values.first(), values.last()) else {
        return "no value".to_owned();
    };
    let median = median(values);
    format!(
        "median {median:.1} {unit}, {smallest:.1} to {largest:.1}, {} runs",
        values.len()
    )
}

/// The median of a sorted series that is not empty.
pub fn median(sorted: &[f64]) -> f64 {
    let middle = sorted.len() / 2;
    if sorted.len().is_multiple_of(2) {
        f64::midpoint(sorted[middle - 1], sorted[middle])
    } else {
        sorted[middle]
    }
}

//! Median, smallest and largest of a series.

pub fn spread(values: &mut [f64], unit: &str) -> String {
    values.sort_by(f64::total_cmp);
    let (Some(smallest), Some(largest)) = (values.first(), values.last()) else {
        return "no value".to_owned();
    };
    let middle = values.len() / 2;
    let median = if values.len().is_multiple_of(2) {
        f64::midpoint(values[middle - 1], values[middle])
    } else {
        values[middle]
    };
    format!(
        "median {median:.1} {unit}, {smallest:.1} to {largest:.1}, {} runs",
        values.len()
    )
}

pub fn km_per_hour_to_meters_per_second(km_h: f64) -> f64 {
    // 1 km = 1000 m, 1 h = 3600 s => factor = 1000 / 3600 = 1 / 3.6
    km_h / 3.6
}
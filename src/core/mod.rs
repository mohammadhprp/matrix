unsafe extern "C" {
    fn matrix_columns(width: u64) -> u64;
    fn matrix_rank(
        name: *const u8,
        n: usize,
        fields: *const u8,
        m: usize,
        q: *const u8,
        k: usize,
    ) -> i32;
    fn matrix_select(current: i32, count: i32, delta: i32) -> i32;
    fn matrix_cells(space: u64, step: u64, limit: u64) -> u64;
}

pub fn rank(name: &str, fields: &str, q: &str) -> i32 {
    // SAFETY: Blood borrows these valid UTF-8 byte slices only during this call.
    unsafe {
        matrix_rank(
            name.as_ptr(),
            name.len(),
            fields.as_ptr(),
            fields.len(),
            q.as_ptr(),
            q.len(),
        )
    }
}

pub fn select(current: i32, count: usize, delta: i32) -> i32 {
    // SAFETY: all arguments are by value, matching matrix.h.
    unsafe { matrix_select(current, count as i32, delta) }
}

pub fn cells(space: f32, step: f32, limit: u16) -> u16 {
    // SAFETY: all arguments are by value, matching matrix.h.
    unsafe {
        matrix_cells(
            (space * 100.) as u64,
            (step * 100.).round() as u64,
            limit.into(),
        ) as u16
    }
}

pub fn columns(width: f32) -> usize {
    // SAFETY: The generated matrix.h declares a pure u64 -> u64 function.
    unsafe { matrix_columns(width as u64) as usize }
}

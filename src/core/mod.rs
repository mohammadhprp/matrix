unsafe extern "C" {
    fn matrix_columns(width: u64) -> u64;
}

pub fn columns(width: f32) -> usize {
    // SAFETY: The generated matrix.h declares a pure u64 -> u64 function.
    unsafe { matrix_columns(width as u64) as usize }
}

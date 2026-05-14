#[cfg(test)]
mod tests {
    use std::ffi::CString;
    use crate::{errors::PluginError, flip_horizontal, parse_params, process_image, process_image_inner};

    #[test]
    fn test_parse_params() {
        let params = CString::new("horizontal=true\nvertical=false").unwrap();
        let parsed = parse_params(params.as_ptr()).unwrap();

        assert!(parsed.horizontal);
        assert!(!parsed.vertical);

        let params = CString::new("vertical: true").unwrap();
        let parsed = parse_params(params.as_ptr()).unwrap();

        assert!(parsed.vertical);
        assert!(!parsed.horizontal);
    }

    #[test]
    fn test_flip_horizontal() {
        let mut pixels = [1, 0, 0, 255, 2, 0, 0, 255, 3, 0, 0, 255, 4, 0, 0, 255];

        flip_horizontal(2, 2, &mut pixels);
        assert_eq!(pixels, [3, 0, 0, 255, 4, 0, 0, 255, 1, 0, 0, 255, 2, 0, 0, 255]);
    }

    #[test]
    fn process_image_applies_both_flips() {
        let mut pixels = [1, 0, 0, 255, 2, 0, 0, 255, 3, 0, 0, 255, 4, 0, 0, 255];
        let params = CString::new("horizontal=true\nvertical = true").unwrap();
        let _ = process_image_inner(2, 2, pixels.as_mut_ptr(), params.as_ptr());
        assert_eq!(pixels, [4, 0, 0, 255, 3, 0, 0, 255, 2, 0, 0, 255, 1, 0, 0, 255]);
    }

    #[test]
    fn parse_params_returns_error_on_null_params() {
        let result = parse_params(std::ptr::null());

        assert!(matches!(result, Err(PluginError::NullParams)));
    }

    #[test]
    fn process_image_with_null_data_does_not_panic() {
        let params = CString::new("horizontal=true\nvertical=false").unwrap();

        unsafe {
            process_image(2, 1, std::ptr::null_mut(), params.as_ptr());
        }
    }

    #[test]
    fn process_image_with_null_params_does_not_change_pixels() {
        let mut pixels = [1, 0, 0, 255, 2, 0, 0, 255];

        let original = pixels.clone();

        unsafe {
            process_image(2, 1, pixels.as_mut_ptr(), std::ptr::null());
        }

        assert_eq!(pixels, original);
    }
}
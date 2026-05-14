#[cfg(test)]
mod tests {
    use std::ffi::CString;

    use crate::{blur, errors::PluginError, parse_params, process_image};

    #[test]
    fn test_parse_params() {
        let params = CString::new("radius = 2\nunexpected=invalid").unwrap();
        let parsed = parse_params(params.as_ptr()).unwrap();
        assert_eq!(parsed.radius, 2);
        assert_eq!(parsed.iterations, 0);
    }

    #[test]
    fn test_blur_with_zero_radius_does_nothing() {
        let mut pixels: [u8; 8] = [1, 0, 0, 255, 2, 0, 0, 255];
        let original = pixels.clone();
        blur(2, 1, &mut pixels, 0, 1);
        assert_eq!(pixels, original);
    }

    #[test]
    fn parse_params_returns_error_on_null_params() {
        let result = parse_params(std::ptr::null());

        assert!(matches!(result, Err(PluginError::NullParams)));
    }

    #[test]
    fn process_image_with_null_data_does_not_panic() {
        let params = CString::new("radius=1\niterations=1").unwrap();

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
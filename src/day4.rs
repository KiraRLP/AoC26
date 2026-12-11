use std::ops::ControlFlow;

pub fn day4_1(input: &str) -> usize {
    let codes: Vec<Barcode> = input
        .lines()
        .map(|x| {
            let code = x.into();
            Barcode { code }
        })
        .collect();
    let mut cost = 0;
    for code in codes {
        cost += pattern(code).len();
    }
    cost
}
fn pattern(barcode: Barcode) -> Vec<u8> {
    (1..=barcode.code.len()).flat_map(|pattern_len|{
        barcode
            .code
            .as_bytes()
            .chunks(pattern_len)
            .try_fold(vec![b'?'; pattern_len], |mut pattern, chunk| {
                let matches = chunk
                    .iter()
                    .zip(pattern.iter_mut())
                    .all(|(chunk, pattern)| {
                        if *pattern == b'?' {
                            *pattern = *chunk;
                            return true;
                        }
                        *chunk == *pattern || *chunk == b'?'
                    });
                if matches{
                    ControlFlow::Continue(pattern)
                }else { ControlFlow::Break(()) }
            }).continue_value()}).next().unwrap()
}
#[derive(Clone, Debug)]
struct Barcode {
    code: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(pattern(Barcode{code:"???".into()}), b"?");
        assert_eq!(pattern(Barcode{code:"bbbb".into()}), b"b");
        assert_eq!(pattern(Barcode{code:"??h?".into()}), b"h");
        assert_eq!(pattern(Barcode{code:"??bg?v??".into()}), b"?vbg");
    }
}
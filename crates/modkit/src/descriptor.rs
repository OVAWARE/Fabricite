//! Java method and field descriptors such as `(Ljava/lang/String;I)Z`.

/// The parameter types of a method descriptor, each as its own descriptor.
pub fn parameters(descriptor: &str) -> Vec<&str> {
    let Some(inside) = descriptor.strip_prefix('(').and_then(|rest| rest.split(')').next()) else {
        return Vec::new();
    };
    let bytes = inside.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let start = at;
        while bytes[at] == b'[' {
            at += 1;
        }
        if bytes[at] == b'L' {
            while at < bytes.len() && bytes[at] != b';' {
                at += 1;
            }
        }
        at += 1;
        out.push(&inside[start..at.min(inside.len())]);
    }
    out
}

pub fn return_type(descriptor: &str) -> &str {
    descriptor.rsplit(')').next().unwrap_or("V")
}

/// The class a reference descriptor names: `Lfoo/Bar;` gives `foo/Bar`, and an array descriptor stays as it is.
pub fn class_of(descriptor: &str) -> &str {
    descriptor.strip_prefix('L').and_then(|rest| rest.strip_suffix(';')).unwrap_or(descriptor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_parameters() {
        assert_eq!(parameters("(I[[JLjava/lang/String;[Lfoo/Bar;D)V"), vec!["I", "[[J", "Ljava/lang/String;", "[Lfoo/Bar;", "D"]);
        assert_eq!(parameters("()V"), Vec::<&str>::new());
        assert_eq!(return_type("(I)Ljava/lang/String;"), "Ljava/lang/String;");
        assert_eq!(class_of("Ljava/lang/String;"), "java/lang/String");
    }
}

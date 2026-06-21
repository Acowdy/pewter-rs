use crate::compile::{
    CompileError::{self, CodegenError},
    compile_source_to_object,
};
use std::sync::OnceLock;
use tempfile::NamedTempFile;

fn find_cc() -> Result<String, CompileError> {
    static CACHE: OnceLock<Result<String, CompileError>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            for name in &["cc", "gcc", "clang"] {
                if std::process::Command::new(name)
                    .arg("--version")
                    .output()
                    .is_ok()
                {
                    return Ok(name.to_string());
                }
            }
            Err(CompileError::CodegenError(
                "cc not found: install a C compiler or ensure cc is on your PATH".to_string(),
            ))
        })
        .clone()
}

#[cfg(target_os = "macos")]
const ENTRY_POINT: &str = "_start";

#[cfg(not(target_os = "macos"))]
const ENTRY_POINT: &str = "start";

pub fn compile_to_executable(source: &str, output_path: &str) -> Result<(), CompileError> {
    let object_file = NamedTempFile::new().or(Err(CodegenError(
        "unable to create a temporary file".to_string(),
    )))?;
    let object_path = object_file.path().to_str().unwrap();

    compile_source_to_object(source, object_path, true)?;

    let cc = find_cc()?;

    let status = std::process::Command::new(&cc)
        .args([
            &object_path,
            "-o",
            output_path,
            "-nostartfiles",
            "-e",
            ENTRY_POINT,
        ])
        .status()
        .map_err(|e| CompileError::CodegenError(format!("linker execution failed: {}", e)))?;

    if !status.success() {
        return Err(CompileError::CodegenError("linking failed".to_string()));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn require_cc() -> bool {
        match find_cc() {
            Ok(_) => true,
            Err(_) => {
                eprintln!("cc not found, skipping executable test");
                false
            }
        }
    }

    #[test]
    fn test_executable_no_main_error() {
        let result = compile_to_executable("func foo(): i32 return 1 end", "test_exe");
        assert!(result.is_err());
    }

    #[test]
    fn test_executable_returning_i32() {
        if !require_cc() {
            return;
        }
        let path = "test_exe_ret";
        compile_to_executable("func main(): i32 return 42 end", path).unwrap();
        let output = std::process::Command::new(format!("./{}", path))
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(42));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn test_executable_void_main() {
        if !require_cc() {
            return;
        }
        let path = "test_exe_void";
        compile_to_executable("func main() end", path).unwrap();
        let output = std::process::Command::new(format!("./{}", path))
            .output()
            .unwrap();
        assert!(output.status.success());
        std::fs::remove_file(path).unwrap();
    }
}

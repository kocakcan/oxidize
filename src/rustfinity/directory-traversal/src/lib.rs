use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Lists all files (not directories) in a directory.
/// This is non-recursive - only immediate children are listed.
///
/// # Arguments
///
/// * `dir` - The directory path to list files from
///
/// # Returns
///
/// A `Result` containing a `Vec<PathBuf>` of file paths, or an `io::Error`
pub fn list_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    // TODO: Implement this function
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            files.push(path);
        }
    }
    Ok(files)
}

/// Lists all subdirectories in a directory.
/// This is non-recursive - only immediate children are listed.
///
/// # Arguments
///
/// * `dir` - The directory path to list subdirectories from
///
/// # Returns
///
/// A `Result` containing a `Vec<PathBuf>` of directory paths, or an `io::Error`
pub fn list_directories(dir: &Path) -> io::Result<Vec<PathBuf>> {
    // TODO: Implement this function
    let mut dirs = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            dirs.push(path);
        }
    }
    Ok(dirs)
}

/// Recursively lists all files and directories in a directory tree.
///
/// # Arguments
///
/// * `dir` - The root directory to traverse
///
/// # Returns
///
/// A `Result` containing a `Vec<PathBuf>` of all paths (files and directories), or an `io::Error`
pub fn list_all_recursive(dir: &Path) -> io::Result<Vec<PathBuf>> {
    // TODO: Implement this function
    let mut results = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        results.push(path.clone());
        if path.is_dir() {
            let mut sub_results = list_all_recursive(&path)?;
            results.append(&mut sub_results);
        }
    }
    Ok(results)
}

/// Finds all files with a given extension recursively.
///
/// # Arguments
///
/// * `dir` - The root directory to search
/// * `ext` - The file extension to match (without the leading dot)
///
/// # Returns
///
/// A `Result` containing a `Vec<PathBuf>` of matching file paths, or an `io::Error`
pub fn find_by_extension(dir: &Path, ext: &str) -> io::Result<Vec<PathBuf>> {
    // TODO: Implement this function
    let mut results = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let mut sub_results = find_by_extension(&path, ext)?;
            results.append(&mut sub_results);
        } else if path.extension().map_or(false, |e| e == ext) {
            results.push(path);
        }
    }
    Ok(results)
}

/// Finds all files or directories matching a name exactly (recursive).
///
/// # Arguments
///
/// * `dir` - The root directory to search
/// * `name` - The exact file or directory name to match
///
/// # Returns
///
/// A `Result` containing a `Vec<PathBuf>` of matching paths, or an `io::Error`
pub fn find_by_name(dir: &Path, name: &str) -> io::Result<Vec<PathBuf>> {
    // TODO: Implement this function
    let mut results = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.file_name().map_or(false, |n| n == name) {
            results.push(path.clone());
        }
        if path.is_dir() {
            let mut sub_results = find_by_name(&path, name)?;
            results.append(&mut sub_results);
        }
    }
    Ok(results)
}

/// Calculates the total size of all files in a directory tree.
///
/// # Arguments
///
/// * `dir` - The root directory to calculate size for
///
/// # Returns
///
/// A `Result` containing the total size in bytes, or an `io::Error`
pub fn calculate_dir_size(dir: &Path) -> io::Result<u64> {
    // TODO: Implement this function
    let mut total_size = 0;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            total_size += calculate_dir_size(&path)?;
        } else {
            total_size += entry.metadata()?.len();
        }
    }
    Ok(total_size)
}

/// Counts all files (not directories) in a directory tree recursively.
///
/// # Arguments
///
/// * `dir` - The root directory to count files in
///
/// # Returns
///
/// A `Result` containing the file count, or an `io::Error`
pub fn count_files_recursive(dir: &Path) -> io::Result<usize> {
    // TODO: Implement this function
    let mut count = 0;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            count += count_files_recursive(&path)?;
        } else {
            count += 1;
        }
    }
    Ok(count)
}

pub fn main() {
    // Example usage - this will work once you implement the functions
    let test_dir = Path::new(".");

    println!("Listing files in current directory:");
    match list_files(test_dir) {
        Ok(files) => {
            for file in files {
                println!("  File: {}", file.display());
            }
        }
        Err(e) => println!("  Error: {}", e),
    }

    println!("\nListing directories:");
    match list_directories(test_dir) {
        Ok(dirs) => {
            for dir in dirs {
                println!("  Dir: {}", dir.display());
            }
        }
        Err(e) => println!("  Error: {}", e),
    }

    println!("\nFinding .rs files:");
    match find_by_extension(test_dir, "rs") {
        Ok(files) => {
            for file in files {
                println!("  {}", file.display());
            }
        }
        Err(e) => println!("  Error: {}", e),
    }

    println!("\nCounting files recursively:");
    match count_files_recursive(test_dir) {
        Ok(count) => println!("  Total files: {}", count),
        Err(e) => println!("  Error: {}", e),
    }

    println!("\nCalculating directory size:");
    match calculate_dir_size(test_dir) {
        Ok(size) => println!("  Total size: {} bytes", size),
        Err(e) => println!("  Error: {}", e),
    }
}

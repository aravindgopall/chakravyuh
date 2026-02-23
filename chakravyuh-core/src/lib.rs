//! Chakravyuh core library
//! 
//! Provides the core functionality for checkpointed workspace management.

pub mod cgroup;
pub mod config;
pub mod fs;
pub mod output;
pub mod store;
pub mod types;

pub use config::Config;
pub use output::*;
pub use store::Chakravyuh;
pub use types::Limits;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn setup_test_workspace() -> (TempDir, PathBuf) {
        let tmpdir = TempDir::new().expect("Failed to create temp dir");
        let path = tmpdir.path().to_path_buf();
        (tmpdir, path)
    }

    #[test]
    fn test_chakravyuh_init() {
        let (_tmpdir, root) = setup_test_workspace();
        let mut chakravyuh = Chakravyuh::open_or_create(&root).expect("Failed to create chakravyuh");
        chakravyuh.init().expect("Failed to init");

        // Verify store directory was created
        let store_dir = root.join(".chakravyuh");
        assert!(store_dir.exists(), "Store directory should exist");
        assert!(store_dir.join("snapshots").exists(), "Snapshots dir should exist");
        assert!(store_dir.join("actions").exists(), "Actions dir should exist");
        assert!(store_dir.join("refs").exists(), "Refs dir should exist");
    }

    #[test]
    fn test_chakravyuh_multiple_init_idempotent() {
        let (_tmpdir, root) = setup_test_workspace();
        let mut chakravyuh = Chakravyuh::open_or_create(&root).expect("Failed to create chakravyuh");
        
        // Init twice should not fail
        chakravyuh.init().expect("First init failed");
        chakravyuh.init().expect("Second init failed - should be idempotent");

        let store_dir = root.join(".chakravyuh");
        assert!(store_dir.exists());
    }

    #[test]
    fn test_chakravyuh_stores_dir_path() {
        let (_tmpdir, root) = setup_test_workspace();
        let chakravyuh = Chakravyuh::open_or_create(&root).expect("Failed to create chakravyuh");
        let expected_dir = root.join(".chakravyuh");
        
        assert_eq!(chakravyuh.dir(), expected_dir);
    }

    #[test]
    fn test_init_creates_initial_snapshot() {
        let (_tmpdir, root) = setup_test_workspace();
        
        // Create a test file in workspace
        fs::write(root.join("test.txt"), "hello").expect("Failed to write test file");
        
        let mut chakravyuh = Chakravyuh::open_or_create(&root).expect("Failed to create chakravyuh");
        chakravyuh.init().expect("Failed to init");

        // Should have created HEAD ref
        let head_path = root.join(".chakravyuh/refs/HEAD.json");
        assert!(head_path.exists(), "HEAD reference should exist");
    }

    #[test]
    fn test_chakravyuh_stores_all_required_dirs() {
        let (_tmpdir, root) = setup_test_workspace();
        let mut chakravyuh = Chakravyuh::open_or_create(&root).expect("Failed to create chakravyuh");
        chakravyuh.init().expect("Failed to init");

        let store_dir = root.join(".chakravyuh");
        
        // Verify all required directories are created
        assert!(store_dir.join("snapshots").exists());
        assert!(store_dir.join("actions").exists());
        assert!(store_dir.join("refs").exists());
        assert!(store_dir.join("tmp").exists());
        assert!(store_dir.join("objects").exists());
        assert!(store_dir.join("checkout-backups").exists());
    }

    #[test]
    fn test_chakravyuh_open_existing() {
        let (_tmpdir, root) = setup_test_workspace();
        
        // Initialize once
        {
            let mut chakravyuh = Chakravyuh::open_or_create(&root).expect("Failed to create chakravyuh");
            chakravyuh.init().expect("Failed to init");
        }
        
        // Open again should work
        let chakravyuh = Chakravyuh::open_or_create(&root).expect("Failed to open existing chakravyuh");
        assert_eq!(chakravyuh.dir(), root.join(".chakravyuh"));
    }

    #[test]
    fn test_chakravyuh_with_file_in_workspace() {
        let (_tmpdir, root) = setup_test_workspace();
        
        // Create multiple files
        fs::write(root.join("file1.txt"), "content1").expect("Failed to write file1");
        fs::write(root.join("file2.txt"), "content2").expect("Failed to write file2");
        fs::create_dir(root.join("subdir")).expect("Failed to create subdir");
        fs::write(root.join("subdir/file3.txt"), "content3").expect("Failed to write file3");
        
        let mut chakravyuh = Chakravyuh::open_or_create(&root).expect("Failed to create chakravyuh");
        chakravyuh.init().expect("Failed to init");

        // Verify store was created
        let store_dir = root.join(".chakravyuh");
        assert!(store_dir.exists());
    }
}

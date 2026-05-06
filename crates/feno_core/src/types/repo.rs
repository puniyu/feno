pub struct RepoPath {
    owner: String,
    repo: String,
}

impl RepoPath {
    pub fn new(owner: String, repo: String) -> Self {
        Self { owner, repo }
    }
    pub fn owner(&self) -> &str {
        &self.owner
    }
    pub fn repo(&self) -> &str {
        &self.repo
    }
}
#[derive(Clone, Copy)]
pub enum Folder {
    Tags(i64),
    Posts(i64),
    Projects(i64),
    Users(i64),
    Comments(i64),
    Messages(i64)
}

impl Folder {
    pub fn to_string(&self) -> String {
        match self {
            Folder::Tags(id) => format!("tags/{id}"),
            Folder::Posts(id) => format!("posts/{id}"),
            Folder::Projects(id) => format!("projects/{id}"),
            Folder::Users(id) => format!("users/{id}"),
            Folder::Comments(id) => format!("comments/{id}"),
            Folder::Messages(id) => format!("messages/{id}")
        }
    }
}

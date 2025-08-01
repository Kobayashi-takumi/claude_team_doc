use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_role_descriptions() {
        assert_eq!(Role::Brain.description(), "ワークフロー管理・要求分析");
        assert_eq!(Role::Arch.description(), "システム設計・実装方針策定");
        assert_eq!(Role::DB.description(), "データベース設計・データモデリング");
        assert_eq!(Role::Dev.description(), "実装・コーディング");
    }

    #[test]
    fn test_new_agent_creation() {
        let brain = Agent::new("brain", Role::Brain);
        assert_eq!(brain.name, "brain");
        assert!(matches!(brain.role, Role::Brain));
        assert_eq!(brain.tmux_pane, "claude_team_doc:0.0");

        let arch = Agent::new("arch", Role::Arch);
        assert_eq!(arch.tmux_pane, "claude_team_doc:0.1");
    }

    #[test]
    fn test_instruction_files() {
        assert_eq!(Role::Brain.instruction_file(), "instructions/brain.md");
        assert_eq!(Role::Arch.instruction_file(), "instructions/arch.md");
        assert_eq!(Role::DB.instruction_file(), "instructions/db.md");
        assert_eq!(Role::Dev.instruction_file(), "instructions/dev.md");
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Role {
    Brain,
    Arch,
    DB,
    Dev,
}

impl Role {
    pub fn description(&self) -> &'static str {
        match self {
            Role::Brain => "ワークフロー管理・要求分析",
            Role::Arch => "システム設計・実装方針策定",
            Role::DB => "データベース設計・データモデリング",
            Role::Dev => "実装・コーディング",
        }
    }

    pub fn instruction_file(&self) -> &'static str {
        match self {
            Role::Brain => "instructions/brain.md",
            Role::Arch => "instructions/arch.md",
            Role::DB => "instructions/db.md",
            Role::Dev => "instructions/dev.md",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub name: String,
    pub role: Role,
    pub tmux_pane: String,
    pub status: AgentStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AgentStatus {
    Idle,
    Working,
    WaitingForResponse,
    Completed,
    Failed(String),
}

impl Agent {
    pub fn new(name: &str, role: Role) -> Self {
        let pane_index = match &role {
            Role::Brain => "0.0",
            Role::Arch => "0.1",
            Role::DB => "0.2",
            Role::Dev => "0.3",
        };

        Self {
            name: name.to_string(),
            role,
            tmux_pane: format!("claude_team_doc:{}", pane_index),
            status: AgentStatus::Idle,
        }
    }
}

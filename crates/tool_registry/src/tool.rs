//! [`ChatTool`] trait and [`ToolDefinition`] metadata.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What calling a tool does to the state it works on.
///
/// A tool declares it with `#[tool(effect = "...")]`, [`ChatTool::effect`] or
/// [`DynamicToolBuilder::effect`](crate::DynamicToolBuilder::effect), so that a
/// client can tell which calls need a person's approval.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolEffect {
    /// Reads and changes nothing.
    ReadOnly,
    /// Changes something; nothing a person made is lost by it.
    Writes,
    /// Like [`Writes`](Self::Writes), and the same call again changes nothing more.
    WritesIdempotent,
    /// May delete or overwrite something a person made.
    Destructive,
}

/// A single AI-callable tool.
///
/// Implement this trait on a zero-sized struct and register it with [`ToolRegistry`].
/// All methods are `&self` so the struct can be `Arc`-shared across threads.
pub trait ChatTool: Send + Sync {
    /// Short, unique snake_case name used by the LLM to invoke this tool.
    fn name(&self) -> &str;

    /// Human-readable description sent to the LLM in the system prompt / tool list.
    fn description(&self) -> &str;

    /// JSON Schema object describing the accepted `arguments` payload.
    ///
    /// Minimum valid value: `json!({"type": "object", "properties": {}})`.
    fn parameters_schema(&self) -> Value;

    /// Optional category for grouping tools in the system prompt.
    fn category(&self) -> Option<&str> {
        None
    }

    /// What a call does to the state it works on. `None` when the tool does
    /// not say: a caller then has to assume that it writes.
    fn effect(&self) -> Option<ToolEffect> {
        None
    }

    /// Execute the tool with the provided arguments and caller context.
    fn execute(
        &self,
        args: Value,
        ctx: &crate::ToolContext,
    ) -> anyhow::Result<Value>;

    /// Return the [`ToolDefinition`] metadata derived from this tool's trait methods.
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: self.name().to_string(),
            description: self.description().to_string(),
            parameters_schema: self.parameters_schema(),
            category: self.category().map(|s| s.to_string()),
            effect: self.effect(),
        }
    }
}

/// Serialisable metadata for a single tool — used when building LLM request payloads.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub parameters_schema: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<ToolEffect>,
}

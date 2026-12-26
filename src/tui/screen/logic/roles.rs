//! Roles: the frame's emphasis vocabulary. One name per visual job, so no
//! renderer ever picks a raw SGR code and every theme answers the same set.
//! Adding a role means one entry here and one code per theme; the
//! completeness test fails until every theme answers it.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    /// Identity and screen titles.
    Title,
    /// The primary voice: the active harness, cursor pointer, active rule.
    Accent,
    /// The second voice: Labs, command palette, converse reply side.
    Accent2,
    /// Field labels, keycaps, and commands.
    Label,
    /// Field values and primary body text (inherits terminal foreground).
    Value,
    /// Secondary chrome text, hints, and descriptions.
    Dim,
    /// Ready / healthy / passed outcomes.
    Ok,
    /// Attention / retiring / Normal-mode / confirmation states.
    Warn,
    /// Errors and failed checks.
    Err,
    /// Subtle hairline dividers and structural rules.
    Rule,
    /// Full-width focused row highlight in interactive lists.
    Selected,
    /// Subtle surface pill for mode and status badges.
    Badge,
}

/// The number of roles; the palette table is sized by it.
pub const COUNT: usize = 12;

/// Every role, in table order -- the completeness test walks this.
#[cfg(test)]
pub const ALL: [Role; COUNT] = [
    Role::Title,
    Role::Accent,
    Role::Accent2,
    Role::Label,
    Role::Value,
    Role::Dim,
    Role::Ok,
    Role::Warn,
    Role::Err,
    Role::Rule,
    Role::Selected,
    Role::Badge,
];

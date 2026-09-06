"""Deterministic assertions and parity normalization for live-workflow evals."""

from __future__ import annotations

from typing import Any


VOLATILE_KEYS = {
    "created_at",
    "modified_at",
    "projection",
    "sequence",
    "settled_projection",
    "accepted_projection",
}
IDENTITY_KEYS = {
    "active_chart",
    "active_view",
    "chart",
    "definition_id",
    "draft_chart",
    "durable_chart",
    "instance_id",
    "resource_id",
    "view_id",
    "workspace_id",
}


def approximately(actual: float, expected: float, tolerance: float) -> None:
    if abs(actual - expected) > tolerance:
        raise AssertionError(f"{actual} is not within {tolerance} of {expected}")


def circularly_approximately(actual: float, expected: float, tolerance: float) -> None:
    difference = abs((actual - expected + 180.0) % 360.0 - 180.0)
    if difference > tolerance:
        raise AssertionError(
            f"circular difference {difference} exceeds {tolerance}: {actual} vs {expected}"
        )


def normalize_parity(value: Any) -> Any:
    """Alias generated identities consistently; preserve ownership and list ordering."""
    import re
    aliases: dict[str, str] = {}
    uuid = re.compile(r"^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$")

    def alias(identity: str) -> str:
        if identity not in aliases:
            aliases[identity] = f"identity-{len(aliases) + 1}"
        return aliases[identity]

    def visit(item: Any, field: str = "") -> Any:
        if isinstance(item, dict):
            return {
                alias(key) if uuid.fullmatch(key) else key: visit(child, key)
                for key, child in sorted(item.items()) if key not in VOLATILE_KEYS
            }
        if isinstance(item, list):
            return [visit(child, field) for child in item]
        if isinstance(item, str) and (field in IDENTITY_KEYS or uuid.fullmatch(item)):
            return alias(item)
        return item

    return visit(value)

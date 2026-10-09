"""Canonical serialization/provenance checks for Ziwei chart state."""
from __future__ import annotations
from hashlib import sha256
import json
from typing import Mapping


def canonical_state_json(state:Mapping[str,object])->str:
    if state.get("namespace") not in {"NATAL","DYNAMIC"}: raise ValueError("state namespace required")
    return json.dumps(state,ensure_ascii=False,sort_keys=True,separators=(",",":"),default=str)


def state_sha256(state:Mapping[str,object])->str:
    return sha256(canonical_state_json(state).encode("utf-8")).hexdigest()


def assert_natal_provenance(state:Mapping[str,object])->None:
    if state.get("namespace")!="NATAL": raise ValueError("NATAL state required")
    profiles=state.get("profiles")
    if not isinstance(profiles,dict) or not all(profiles.values()): raise ValueError("all natal profile ids required")
    bi=state.get("birth_input",{})
    if not bi.get("calendar_provenance") or not bi.get("calendar_resolver_profile"):
        raise ValueError("calendar provenance/profile required")

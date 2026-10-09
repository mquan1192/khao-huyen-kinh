from __future__ import annotations
import importlib.util, sys
from pathlib import Path

def load_module(path: str|Path, name: str):
    path=Path(path)
    spec=importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise ImportError(f"Cannot build spec for {path}")
    module=importlib.util.module_from_spec(spec)
    sys.modules[name]=module
    try:
        spec.loader.exec_module(module)
    except Exception:
        sys.modules.pop(name, None)
        raise
    return module

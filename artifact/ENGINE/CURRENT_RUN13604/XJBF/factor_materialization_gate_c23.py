import yaml
from pathlib import Path
D=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'FACTOR_REGISTRY_XJBF_V5_C23.yaml').read_text(encoding='utf-8'))
def state(name):
    if name in D['remaining_unresolved']: return 'BLOCKED_BY_OPERATOR'
    if name in D['alias_materializations']: return 'MATERIALIZED_ALIAS_PROFILE'
    if name in D['direct_materializations']: return 'MATERIALIZED_SOURCE_PROFILE'
    return 'INHERITED_MATERIALIZED_OR_UNKNOWN'
def coverage(): return (D['materialized_factor_count'],D['factor_count'])

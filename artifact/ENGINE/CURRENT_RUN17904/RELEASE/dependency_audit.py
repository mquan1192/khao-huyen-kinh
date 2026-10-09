from pathlib import Path
MANDATORY={'python_runtime','root_manifest','capability_registry','profile_registry','claim_firewall','tests'}
OPTIONAL={'facsimile_assets','historical_calendar_tables','extra_family_profiles'}
def classify(dep):
 if dep in MANDATORY:return 'MANDATORY'
 if dep in OPTIONAL:return 'OPTIONAL'
 return 'UNKNOWN'
def missing_effect(dep):
 c=classify(dep)
 if c=='MANDATORY':return 'BOOT_BLOCKED'
 if c=='OPTIONAL':return 'CAPABILITY_DISABLED_OR_REDUCED'
 return 'FAIL_CLOSED_UNKNOWN_DEPENDENCY'
def deterministic_path(root,rel):
 p=(Path(root)/rel).resolve();r=Path(root).resolve()
 return str(p) if p==r or r in p.parents else None
def requires_chat_memory(): return False

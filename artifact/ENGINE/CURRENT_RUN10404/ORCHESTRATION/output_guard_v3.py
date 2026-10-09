def strong_output_allowed(core_integrity,required_capabilities,*,partial_disclosed=False,empirical_claim=False,real_dataset=False,empirical_validated=False):
 if not core_integrity:return False
 if any(s.startswith(('BLOCKED','UNKNOWN')) for s in required_capabilities):return False
 if any('PARTIAL' in s for s in required_capabilities) and not partial_disclosed:return False
 if empirical_claim and not (real_dataset and empirical_validated):return False
 return True
def label(status): return 'PARTIAL' if 'PARTIAL' in status else ('BLOCKED' if 'BLOCKED' in status else status)

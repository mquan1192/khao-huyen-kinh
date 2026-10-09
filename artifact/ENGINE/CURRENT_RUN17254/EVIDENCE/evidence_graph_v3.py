CHAIN=('WORK','WITNESS','PASSAGE','READING','RULE_EXTRACTION','OPERATIONAL_PROFILE','CODE','FIXTURE','CAPABILITY')
def qualify(node):
 missing=[k for k in CHAIN if not node.get(k)]
 return {'status':'COMPLETE_CHAIN' if not missing else 'INCOMPLETE_CHAIN','missing':missing,'capability_eligible':not missing}
def dependency_edges(node):
 return [(CHAIN[i],CHAIN[i+1]) for i in range(len(CHAIN)-1) if node.get(CHAIN[i]) and node.get(CHAIN[i+1])]
def source_indexed_is_executable(node):
 return bool(node.get('CODE') and node.get('FIXTURE') and node.get('OPERATIONAL_PROFILE'))

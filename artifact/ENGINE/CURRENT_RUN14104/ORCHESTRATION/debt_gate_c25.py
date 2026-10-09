PRIORITY={'CRITICAL':0,'HIGH':1,'MEDIUM':2,'EXTERNAL_DEPENDENCY':3}
def can_downgrade(blocker, evidence_chain_complete=False, operator_executed=False):
    if not blocker: return True
    return bool(evidence_chain_complete and operator_executed)
def order(items):
    return sorted(items,key=lambda x:PRIORITY.get(x.get('priority'),99))

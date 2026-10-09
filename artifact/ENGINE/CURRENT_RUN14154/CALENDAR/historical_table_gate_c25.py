def readiness(witness):
    return bool(witness.get('machine_rows',0)>0 and witness.get('page_table_verified',False))
def route_or_block(witness):
    return 'READY' if readiness(witness) else 'BLOCKED_BY_TABLE'

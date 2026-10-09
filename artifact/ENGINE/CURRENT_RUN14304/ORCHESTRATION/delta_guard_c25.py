def valid_delta(before,after,evidence):
    if before.startswith('BLOCKED') and after.startswith(('FULL','GENERIC')): return False
    if before!=after and not evidence: return False
    return True

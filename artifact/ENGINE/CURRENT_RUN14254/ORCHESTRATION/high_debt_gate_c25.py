def state_is_honest(state,open_items):
    if open_items and state in {'FULL','GENERIC_FULL'}: return False
    return True
def next_allowed(open_items): return 'OPERATOR_COMPLETION' if open_items else 'QUALIFICATION'

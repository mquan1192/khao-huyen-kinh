def debt_complete(items):return all(x.get('domain') and x.get('blocker') and x.get('next_action') for x in items)
def conflict_complete(items):return all(x.get('domain') and x.get('issue') and x.get('resolution') for x in items)
def can_silent_normalize():return False

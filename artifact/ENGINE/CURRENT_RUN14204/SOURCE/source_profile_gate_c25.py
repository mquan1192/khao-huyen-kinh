def profile_required(item):
    return item.get('state','').endswith('PROFILE_REQUIRED') or 'PROFILE_SPLIT' in item.get('state','')
def can_genericize(item):
    return False if profile_required(item) else True

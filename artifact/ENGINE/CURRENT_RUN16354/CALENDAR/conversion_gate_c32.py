def convert(request,table):
    if not table.get('full_year_ready'): return {'state':'BLOCKED_BY_TABLE','result':None}
    if request.get('year')!=table.get('year'): return {'state':'BLOCKED_YEAR_NOT_LOADED','result':None}
    if request.get('month') not in table.get('months',{}): return {'state':'BLOCKED_MONTH_MISSING','result':None}
    return {'state':'PROFILE_SPECIFIC_CONVERSION_AVAILABLE','result':table['months'][request['month']]}
def leap_allowed(table): return bool(table.get('full_year_ready') and table.get('leap_structure_verified'))
def extrapolate_missing_year(): return False

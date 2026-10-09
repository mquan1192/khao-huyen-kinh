
WITNESSES={
 'A1237':{'type':'MANUSCRIPT_COPY','calendar_pages':120,'span':'1740-1883','machine_table':False,'errors':'KNOWN_MANY'},
 'R2200':{'type':'PRINT_VANNIEN','span':'1544-1903','machine_table':False,'boundary':'1850_TRANSITION'},
 'VHV2814':{'type':'OFFICIAL_ANNUAL_PRINT','year':1918,'pages':38,'machine_table':False},
}
def witness(k): return WITNESSES[k]
def full_year_ready(k): return bool(WITNESSES[k].get('machine_table'))
def any_ready(): return any(full_year_ready(k) for k in WITNESSES)

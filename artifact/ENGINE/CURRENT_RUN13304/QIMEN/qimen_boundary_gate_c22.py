def validate_output(o):
    if o.get('status')!='EXECUTABLE_NAMED_PROFILE': return False
    return o.get('profile')=='QIMEN_FAQIAO_CTEXT_V1' and o.get('relation') in {'超','接','正授'} and o.get('dun') in {'YANG','YIN'} and o.get('ju') in range(1,10)
def cross_profile_allowed(a,b): return a==b=='QIMEN_FAQIAO_CTEXT_V1'

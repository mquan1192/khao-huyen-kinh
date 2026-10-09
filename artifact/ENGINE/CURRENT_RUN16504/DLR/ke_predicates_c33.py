def yuan_shou(*,upper_controls_lower):
    flags=tuple(bool(x) for x in upper_controls_lower)
    return {'matched':sum(flags)==1,'profile':'LIUREN_DAQUAN_KEJING_V7','rule':'凡一上克下，余課無克'}
def guan_jue(*,horse_in_initial=False,seal_in_transmissions=False,seal_in_initial=False,horse_in_transmissions=False,relevant_to_subject=True):
    matched=relevant_to_subject and ((horse_in_initial and seal_in_transmissions) or (seal_in_initial and horse_in_transmissions))
    return {'matched':matched,'profile':'LIUREN_DAQUAN_KEJING_V8'}
def yang_jiu(*,transmissions_recursive_control=False,spirit_general_conflict=False,stem_branch_on_tomb=False):
    return {'matched':bool(transmissions_recursive_control or spirit_general_conflict or stem_branch_on_tomb),'profile':'LIUREN_DAQUAN_KEJING_V10'}
def universal_64ke_ready(): return False

EARTH={'辰','戌','丑','未'}
def yuanshou(*,upper_controls_lower_count,other_ke_count):
    return upper_controls_lower_count==1 and other_ke_count==0
def guanjue(*,yima_is_use,tiankui_in_transmissions,taichang_in_transmissions):
    return bool(yima_is_use and tiankui_in_transmissions and taichang_in_transmissions)
def youzi(*,transmissions,xunding_is_use=False,tianma_is_use=False):
    return len(transmissions)==3 and all(x in EARTH for x in transmissions) and bool(xunding_is_use or tianma_is_use)
def yangjiu_classification(*,three_transmissions_recursive_ke=False,spirit_general_conflict=False,gan_or_zhi_rides_tomb=False):
    return bool(three_transmissions_recursive_ke or spirit_general_conflict or gan_or_zhi_rides_tomb)
def full_64_operator_ready(): return False

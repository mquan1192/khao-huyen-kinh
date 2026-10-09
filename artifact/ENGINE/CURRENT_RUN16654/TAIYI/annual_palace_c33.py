PALACES=(1,2,3,4,6,7,8,9)
ROLES=('治天','治地','治人')
BRANCHES_REVERSE_FROM_YIN=('寅','丑','子','亥','戌','酉','申','未','午','巳','辰','卯')
def one_based_remainder(value,modulus):
    if not isinstance(value,int) or value<=0: raise ValueError('positive one-based accumulated count required')
    r=value%modulus
    return modulus if r==0 else r
def annual_taiyi(accumulated_count):
    c=one_based_remainder(accumulated_count,24); idx=(c-1)//3
    return {'palace':PALACES[idx],'year_in_palace':(c-1)%3+1,'role':ROLES[(c-1)%3],'within_24':c,'profile':'TAIYI_JINJING_SIKU_ONE_BASED_V1'}
def jishen(accumulated_count):
    c=one_based_remainder(accumulated_count,60)
    return {'branch':BRANCHES_REVERSE_FROM_YIN[(c-1)%12],'within_60':c,'profile':'TAIYI_JINJING_SIKU_ONE_BASED_V1'}
def tianmu_ready(): return False

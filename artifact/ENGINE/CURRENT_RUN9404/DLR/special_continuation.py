PUNISH={'寅':'巳','巳':'申','申':'寅','丑':'戌','戌':'未','未':'丑','子':'卯','卯':'子','辰':'辰','午':'午','酉':'酉','亥':'亥'}
OPP={'子':'午','午':'子','丑':'未','未':'丑','寅':'申','申':'寅','卯':'酉','酉':'卯','辰':'戌','戌':'辰','巳':'亥','亥':'巳'}
def continue_after_ke(initial,plate_state,profile):
 if profile=='LIUREN_DAQUAN_V7_FUYIN_WITH_KE_V1' and plate_state=='FUYIN':
  m=PUNISH[initial];return {'status':'EXECUTABLE_PROFILE_SPECIFIC','three_transmissions':[initial,m,PUNISH[m]]}
 if profile=='LIUREN_CUIYAN_FANYIN_WITH_KE_V1' and plate_state=='FANYIN':
  m=OPP[initial];return {'status':'EXECUTABLE_PROFILE_SPECIFIC','three_transmissions':[initial,m,OPP[m]]}
 if profile=='JINGYOU_FUYIN_WITH_KE_PARTIAL_V1' and plate_state=='FUYIN': return {'status':'PARTIAL_WITNESS_PUNCTUATION_SENSITIVE','initial':initial}
 return {'status':'BLOCKED_PROFILE_MISMATCH'}
def may_claim_jingyou_full(): return False

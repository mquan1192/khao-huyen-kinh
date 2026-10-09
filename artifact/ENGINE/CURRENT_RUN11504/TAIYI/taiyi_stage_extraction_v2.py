STAGES=(
(1,'TAISUI_LOCATION_FOR_JISHEN'),(2,'TAIYI_PALACE_FOR_JIANJIANG'),(3,'TIANMU_FOR_WENCHANG_SHIJI'),(4,'JISHEN_FOR_HOST_GUEST_COUNT'),
(5,'SHIJI_HEDE_TO_WENCHANG'),(6,'TIANMU_DIMU_FOR_HOST_GUEST_COUNTS'),(7,'ZHISUAN_NUMBER_TO_HOST_GUEST_GENERAL_PALACES'),(8,'HOST_GUEST_ZHISUAN_PLACEMENT_RULE'))
def stage(n):
 for no,name in STAGES:
  if no==n:return {'number':no,'name':name,'source_status':'DIRECT_EIGHT_STAGE_TEXT'}
 return None
def stage8_exact_example(count):
 if count==10:return {'status':'DIRECT_EXAMPLE','placed':1}
 if count==24:return {'status':'DIRECT_EXAMPLE','placed':4}
 return {'status':'GENERAL_RULE_NOT_FORMALIZED_FROM_EXAMPLES_ALONE','placed':None}
def full_arithmetic_ready():return False

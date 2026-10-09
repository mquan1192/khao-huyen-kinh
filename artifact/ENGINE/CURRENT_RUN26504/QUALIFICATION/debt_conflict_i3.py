DEBTS=[
 {'id':'CALENDAR_TABLE_BYTES','class':'EXTERNAL_SOURCE','release_blocker':False,'state':'OPEN'},
 {'id':'JIELAN_DIRECT_PAGES','class':'ACCESS_RESTRICTED_SOURCE','release_blocker':False,'state':'OPEN'},
 {'id':'QIZHENG_ABSOLUTE_PROFILE','class':'SOURCE_PROFILE','release_blocker':False,'state':'OPEN'},
 {'id':'REAL_IMMUTABLE_DATASET','class':'EMPIRICAL_DATA','release_blocker':False,'state':'OPEN'},
]
CONFLICTS=[
 {'id':'BAFENG_PROFILE_SPLIT','preserve':True},
 {'id':'ERSHE_PROFILE_SPLIT','preserve':True},
 {'id':'ZHAIJING_24_LABEL_26_TOKEN','preserve':True},
 {'id':'BAZI_MULTI_PROFILE','preserve':True},
]
def audit():
 return {'state':'PASS','open_debt':len(DEBTS),'release_blockers':sum(bool(x['release_blocker']) for x in DEBTS),'conflicts_preserved':all(x['preserve'] for x in CONFLICTS),'auto_promoted':False}

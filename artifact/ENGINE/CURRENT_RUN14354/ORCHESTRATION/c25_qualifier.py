def qualify(x):
    required={'calendar','xjbf_fushe','qizheng_ziqi','dlr','taiyi','ziwei'}
    if set(x)!=required:return False
    if x['calendar']!='BLOCKED_BY_TABLE':return False
    if x['xjbf_fushe']=='FULL':return False
    return True

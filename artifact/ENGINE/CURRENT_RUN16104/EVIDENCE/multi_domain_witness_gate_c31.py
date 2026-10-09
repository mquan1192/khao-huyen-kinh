def taiyi_ready(packet): return bool(packet.get('direct_text') and packet.get('chapter') and packet.get('passage'))
def qizheng_absolute_ready(packet): return bool(packet.get('relative_rule') and packet.get('epoch_mapping') and packet.get('calendar_mapping'))
def fengshui_profile_ready(packet):
    return all(packet.get(k) for k in ('family','work','witness','version','formula'))
def generic_fengshui_allowed(): return False
def predictive_claim_allowed(): return False

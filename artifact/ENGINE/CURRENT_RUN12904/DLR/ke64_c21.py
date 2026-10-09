SOURCE_VOLUMES={7:'課經集一',8:'課經集二',9:'課經集三',10:'課經集四'}
VERIFIED={'元首課':7,'官爵課':8,'遊子課':9,'殃咎課':10}
def source_record(name):
    v=VERIFIED.get(name)
    return None if v is None else {'work':'六壬大全','volume':v,'section':SOURCE_VOLUMES[v],'name':name}
def full_64_operator_ready(): return False
def slot_inventory(): return [{'slot':i,'state':'TRANSCRIPTION_PENDING'} for i in range(1,65)]

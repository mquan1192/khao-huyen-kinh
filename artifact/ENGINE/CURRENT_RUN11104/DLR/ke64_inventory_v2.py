SOURCE_VOLUMES={7:'課經集一',8:'課經集二',9:'課經集三',10:'課經集四'}
DIGITAL_WITNESSES={7:'WIKISOURCE_CTEXT_VERIFIED',8:'WIKISOURCE_VERIFIED',9:'CTEXT_VERIFIED',10:'WIKISOURCE_VERIFIED'}
EXTRACTED_RULE_BODIES={'元首課','知一課','涉害課','官爵課','游子課','殃咎課','昴星'}
def volume_record(volume):
    if volume not in SOURCE_VOLUMES:return None
    return {'work':'六壬大全','volume':volume,'section':SOURCE_VOLUMES[volume],'digital_witness':DIGITAL_WITNESSES[volume]}
def operator_status(name):
    return 'RULE_BODY_EXTRACTED_OR_PREEXISTING' if name in EXTRACTED_RULE_BODIES else 'SOURCE_PRESENT_OPERATOR_NOT_YET_FORMALIZED'
def full_64_operator_ready():return False


BRANCHES='子丑寅卯辰巳午未申酉戌亥'
def fix(i): return i%12
def jielan_auxiliary(soul_index:int, body_index:int, wenqu_index:int, year_branch_index:int):
    return {
      'tiancai':fix(soul_index+year_branch_index),
      'tianshou':fix(body_index+year_branch_index),
      'taifu':fix(wenqu_index+2),
      'fenggao':fix(wenqu_index-2),
    }
def evidence_class(): return 'PASSAGE_TRANSCRIPTION_JIELAN_WORK'
def facsimile_verified(): return False

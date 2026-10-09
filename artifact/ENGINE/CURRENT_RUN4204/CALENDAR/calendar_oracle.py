from __future__ import annotations
from pathlib import Path
import yaml

HERE=Path(__file__).resolve().parent

class VietnamCalendarOracle:
    """Historical regime router. Not yet a lunar-date conversion engine."""
    def __init__(self):
        self.doc=yaml.safe_load((HERE/'VIETNAM_CALENDAR_REGIME_REGISTRY.yaml').read_text(encoding='utf-8'))
        self.profiles={p['profile_id']:p for p in self.doc['regimes']}

    def route(self, year:int, jurisdiction:str):
        hits=[]
        for rule in sorted(self.doc['routing_rules'],key=lambda x:x['priority']):
            c=rule['condition']; lo,hi=c['year_range']
            if c['jurisdiction']==jurisdiction and lo <= year <= hi:
                hits.append(self.profiles[rule['profile_id']])
        if len(hits)==1:
            return {'status':'ROUTED','profile':hits[0],'conversion_status':hits[0]['date_conversion_status']}
        if len(hits)>1:
            return {'status':'AMBIGUOUS','profiles':hits}
        return {'status':'UNRESOLVED','reason':'No exact jurisdiction/year profile. Do not default to modern Vietnamese or Chinese calendar.'}

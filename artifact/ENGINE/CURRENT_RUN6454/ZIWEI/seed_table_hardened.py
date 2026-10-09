"""Run6454 seed-table profile guard."""
from dataclasses import dataclass
from typing import Tuple
RAW='QUANSHU_WIKISOURCE_RAW_TABLE_V2'; REC='QUANSHU_RECONSTRUCTED_CROSSCHECK_V2'
ANOMALY={'bureau':3,'duplicate_day':9,'duplicate_branches':('辰','寅'),'missing_day':5,'reconstructed_branch':'寅'}
# Reuse the already tested reconstructed table by importing from Run4404 when caller adds path.
@dataclass(frozen=True)
class SeedEvidence:
 value:dict; profile_id:str; status:str; scan_verified:bool=False; warnings:Tuple[str,...]=()

def raw_anomaly_report()->dict: return dict(ANOMALY)
def raw_cell(bureau:int,day:int)->SeedEvidence:
 if bureau==3 and day in (5,9):
  raise RuntimeError('raw 木三局 transcription is non-unique/incomplete at day 5/9; raw profile is non-executable here')
 return SeedEvidence({'bureau':bureau,'day':day},RAW,'RAW_LOCATOR_ONLY',warnings=('raw table lookup not materialized as an executable cell map in this hardening layer',))
def reconstructed_cell(bureau:int,day:int, *, reconstructed_table)->SeedEvidence:
 if bureau not in reconstructed_table: raise ValueError('invalid bureau')
 if not 1<=day<=30: raise ValueError('invalid day')
 b=reconstructed_table[bureau][day-1]
 warnings=['digital-transcription reconstruction; physical scan not yet collated']
 if bureau==3 and day==5: warnings.append('木三局 day 5 is reconstructed as 寅 because raw transcription duplicates day 9 and omits day 5')
 return SeedEvidence({'bureau':bureau,'day':day,'紫微':b},REC,'EXECUTABLE_RECONSTRUCTION_CANDIDATE',warnings=tuple(warnings))
def profiles_same_identity()->bool: return False

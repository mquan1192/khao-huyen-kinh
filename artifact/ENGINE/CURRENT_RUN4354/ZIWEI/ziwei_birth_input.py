"""Ziwei birth-input boundary layer — Run4305-4354 candidate.

The module validates and transports already-resolved calendrical state. It does
not implement a universal civil->lunisolar converter, because historical
jurisdiction/witness reconstruction remains a separate problem.
"""
from __future__ import annotations
from dataclasses import dataclass, field
from datetime import datetime
from typing import Optional, Tuple

STEMS = tuple("甲乙丙丁戊己庚辛壬癸")
BRANCHES = tuple("子丑寅卯辰巳午未申酉戌亥")


@dataclass(frozen=True)
class CalendarResolution:
    status: str
    resolver_profile_id: str
    jurisdiction: str
    provenance: str
    calendar_regime_id: Optional[str] = None
    astronomy_used: bool = False
    historical_witness_reconstruction: bool = False

    def validate(self) -> None:
        if self.status not in {"RESOLVED", "UNVERIFIED", "BLOCKED"}:
            raise ValueError("invalid calendar resolution status")
        for name in ("resolver_profile_id", "jurisdiction", "provenance"):
            if not getattr(self, name):
                raise ValueError(f"{name} is required")


@dataclass(frozen=True)
class LunarState:
    year_stem: str
    year_branch: str
    lunar_month: int
    lunar_day: int
    is_leap_month: bool
    leap_month_profile_id: str

    def validate(self) -> None:
        if self.year_stem not in STEMS:
            raise ValueError("invalid lunar year stem")
        if self.year_branch not in BRANCHES:
            raise ValueError("invalid lunar year branch")
        if not 1 <= self.lunar_month <= 12:
            raise ValueError("lunar_month must be 1..12")
        if not 1 <= self.lunar_day <= 30:
            raise ValueError("lunar_day must be 1..30")
        if not self.leap_month_profile_id:
            raise ValueError("leap_month_profile_id is required")


@dataclass(frozen=True)
class HourState:
    hour_branch: str
    hour_boundary_profile_id: str
    derived_from_civil_clock: bool = False

    def validate(self) -> None:
        if self.hour_branch not in BRANCHES:
            raise ValueError("invalid hour branch")
        if not self.hour_boundary_profile_id:
            raise ValueError("hour_boundary_profile_id is required")


@dataclass(frozen=True)
class ZiweiBirthInput:
    civil_datetime: str
    timezone_name: str
    calendar_resolution: CalendarResolution
    lunar_state: LunarState
    hour_state: HourState
    sex_profile_input: str
    day_boundary_profile_id: str = "UNRESOLVED_ZIWEI_DAY_BOUNDARY"
    latitude: Optional[float] = None
    longitude: Optional[float] = None
    uncertainty_minutes: int = 0

    def parsed_datetime(self) -> datetime:
        try:
            dt = datetime.fromisoformat(self.civil_datetime)
        except ValueError as exc:
            raise ValueError("civil_datetime must be ISO-8601") from exc
        if dt.tzinfo is None or dt.utcoffset() is None:
            raise ValueError("civil_datetime must include a UTC offset")
        return dt

    def validate(self) -> Tuple[str, ...]:
        self.parsed_datetime()
        if not self.timezone_name:
            raise ValueError("timezone_name is required")
        self.calendar_resolution.validate()
        self.lunar_state.validate()
        self.hour_state.validate()
        if self.sex_profile_input not in {"M", "F"}:
            raise ValueError("sex_profile_input must be M or F for current historical limit profiles")
        if self.latitude is not None and not -90 <= self.latitude <= 90:
            raise ValueError("latitude out of range")
        if self.longitude is not None and not -180 <= self.longitude <= 180:
            raise ValueError("longitude out of range")
        if self.uncertainty_minutes < 0:
            raise ValueError("uncertainty_minutes must be >= 0")
        warnings = []
        if self.calendar_resolution.status != "RESOLVED":
            warnings.append("calendar state is not RESOLVED; natal computation must remain blocked/preliminary")
        if self.day_boundary_profile_id == "UNRESOLVED_ZIWEI_DAY_BOUNDARY":
            warnings.append("Ziwei day-boundary profile unresolved; do not silently import BaZi convention")
        if self.uncertainty_minutes:
            warnings.append("birth-time uncertainty requires sensitivity analysis across affected double-hours")
        return tuple(warnings)

    @property
    def ready_for_current_natal_core(self) -> bool:
        self.validate()
        return self.calendar_resolution.status == "RESOLVED"


def hour_branch_from_local_clock(civil_datetime: str, *, profile_id: str = "DOUBLE_HOUR_ZI_23_00") -> HourState:
    """Map an aware local civil clock to a 12-branch double-hour.

    This function does NOT change the calendar date. In particular, 23:xx maps
    to 子, but whether that belongs to a new Ziwei day is a separate profile.
    """
    if profile_id != "DOUBLE_HOUR_ZI_23_00":
        raise ValueError(f"unsupported hour-boundary profile: {profile_id}")
    dt = datetime.fromisoformat(civil_datetime)
    if dt.tzinfo is None or dt.utcoffset() is None:
        raise ValueError("civil_datetime must include a UTC offset")
    # 子 spans 23:00-00:59, then every two civil hours advances one branch.
    idx = ((dt.hour + 1) // 2) % 12
    return HourState(BRANCHES[idx], profile_id, True)


def current_core_arguments(birth: ZiweiBirthInput) -> dict:
    """Return only arguments supported by the current partial Ziwei core."""
    warnings = birth.validate()
    if birth.calendar_resolution.status != "RESOLVED":
        raise RuntimeError("calendar state must be RESOLVED before current natal-core computation")
    ls = birth.lunar_state
    return {
        "year_stem": ls.year_stem,
        "year_branch": ls.year_branch,
        "lunar_month": ls.lunar_month,
        "lunar_day": ls.lunar_day,
        "is_leap_month": ls.is_leap_month,
        "hour_branch": birth.hour_state.hour_branch,
        "sex": birth.sex_profile_input,
        "provenance_warnings": warnings,
    }

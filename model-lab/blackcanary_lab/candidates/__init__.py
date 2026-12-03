from .base import Candidate, LicenseRecord, StreamingSpec
from .baselines import Identity, PitchShift
from .cli_candidates import SeedVC, StreamVoiceAnon
from .tvtsyn import TVTSyn

REGISTRY: dict[str, type[Candidate]] = {
    c.name: c for c in (Identity, PitchShift, TVTSyn, StreamVoiceAnon, SeedVC)
}

__all__ = ["Candidate", "LicenseRecord", "StreamingSpec", "REGISTRY"]

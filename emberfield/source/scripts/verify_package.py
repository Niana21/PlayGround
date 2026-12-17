#!/usr/bin/env python3
"""Entry point for the current release. Prior release implementations are in their sourceZIPs."""
from pathlib import Path
import runpy
runpy.run_path(str(Path(__file__).with_name('verify_package_v22.py')),run_name='__main__')

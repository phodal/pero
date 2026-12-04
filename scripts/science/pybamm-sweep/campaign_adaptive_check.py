"""Return the measured terminal voltage only for an independently checked Run."""
import json
import sys

from campaign_check import verify
from dispatch import Observation


def verify_adaptive(request):
    checked = verify(request)
    if checked['status'] == 'consistent':
        messages = Observation.parse(request).result_messages
        result = json.loads(json.loads(messages[0])['content'])
        checked['terminal_voltage_v'] = result['voltage_v'][-1]
    return checked


if __name__ == '__main__':
    print(json.dumps(verify_adaptive(json.load(sys.stdin)), allow_nan=False))

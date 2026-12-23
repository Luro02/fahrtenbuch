import 'package:flutter_test/flutter_test.dart';

import 'package:fahrtenbuch/api.dart';

void main() {
  test('sends the actual point in time as UTC', () {
    final local = DateTime(2026, 3, 1);
    final sent = ApiSession().deserializeDateTime(local)!;

    expect(sent, endsWith('Z'));
    expect(DateTime.parse(sent).isAtSameMomentAs(local), isTrue);
  });
}

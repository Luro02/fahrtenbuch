import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'package:fahrtenbuch/api.dart';
import 'package:fahrtenbuch/pages/expense_form.dart';
import 'package:fahrtenbuch/pages/trip_form.dart';
import 'package:fahrtenbuch/pages/trips_viewer.dart';

import 'api_test.dart' show FakeServer;

void main() {
  late FakeServer server;

  setUp(() {
    server = FakeServer();
    ApiSession().session.httpClientAdapter = server;
    SharedPreferences.setMockInitialValues({});
  });

  Future<Object?> save(WidgetTester tester, Widget form,
      {Map<String, String> input = const {}}) async {
    await tester.pumpWidget(MaterialApp(home: Scaffold(body: form)));
    await tester.pumpAndSettle();
    for (final MapEntry(:key, :value) in input.entries) {
      await tester.enterText(find.widgetWithText(TextField, key), value);
    }
    await tester.tap(find.text('Speichern'));
    await tester.pumpAndSettle();

    return server.requests
        .singleWhere((request) => request.path.contains("/update_"))
        .data;
  }

  testWidgets('saves a corrected trip', (tester) async {
    final body = await save(
        tester,
        const TripForm(trip: {
          "start": 100,
          "end": 150,
          "description": "Einkauf",
          "users": [1, 2],
        }),
        input: {'Kilometerstand Nachher': '160', 'Zweck der Fahrt': ''});

    expect(body, {
      "original_end": 150,
      "start": 100,
      "end": 160,
      "description": "",
      "users": [1, 2],
    });
  });

  testWidgets('locks the odometer values of older trips', (tester) async {
    // an old month is shown, the newest trips are the ones with an id above 2
    Map<String, dynamic> trip(int id) => {
          "id": id,
          "created_at": "2024-03-0${id}T10:00:00Z",
          "start": id * 10,
          "end": id * 10 + 10,
          "price": 0,
          "description": "HN",
          "users": [1],
        };
    server.trips = (request) => [
          for (final id in [5, 4, 3, 2, 1]) trip(id)
        ];
    tester.view.physicalSize = const Size(1200, 800);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(MaterialApp(
        home: Scaffold(
            body: TripsViewer(
                start: DateTime(2024, 3),
                end: DateTime(2024, 4),
                onClosed: () {}))));
    await tester.pumpAndSettle();
    TextField field(String label) =>
        tester.widget(find.widgetWithText(TextField, label));

    // the previous trip of the third newest one must not change
    await tester.longPress(find.textContaining('03/03/2024'));
    await tester.pumpAndSettle();
    expect(field('Kilometerstand Vorher').enabled, isFalse);
    expect(field('Kilometerstand Nachher').enabled, isTrue);

    await tester.tap(find.byIcon(Icons.close));
    await tester.pumpAndSettle();

    // older trips only allow changing the description and the users
    await tester.longPress(find.textContaining('02/03/2024'));
    await tester.pumpAndSettle();
    expect(field('Kilometerstand Vorher').enabled, isFalse);
    expect(field('Kilometerstand Nachher').enabled, isFalse);

    await tester.tap(find.text('Speichern'));
    await tester.pumpAndSettle();
    expect(
        server.requests
            .singleWhere((request) => request.path == "/update_trip")
            .data,
        {
          "original_end": 30,
          "description": "HN",
          "users": [1]
        });
  });

  testWidgets('saves a corrected expense', (tester) async {
    final body = await save(
        tester,
        const ExpenseForm(expense: {
          "id": 7,
          "amount": 1234,
          "description": null,
          "users": [2],
        }),
        input: {'Betrag': '12,50'});

    expect(body, {
      "id": 7,
      "amount": 1250,
      "description": "",
      "users": [2],
    });
  });
}

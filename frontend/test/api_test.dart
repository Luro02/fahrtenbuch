import 'dart:convert';
import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'package:fahrtenbuch/api.dart';

/// Answers requests like the real server.
class FakeServer implements HttpClientAdapter {
  final requests = <RequestOptions>[];
  List<Map<String, dynamic>> Function(RequestOptions) trips = (_) => [];
  String? listUsersError;

  @override
  Future<ResponseBody> fetch(
    RequestOptions options,
    Stream<Uint8List>? requestStream,
    Future<void>? cancelFuture,
  ) async {
    requests.add(options);

    String? error;
    Object? data;
    if (options.path.endsWith("/list_users")) {
      error = listUsersError;
      data = [
        [1, "Lucas"],
        [2, "Maria"],
      ];
    } else if (options.path.endsWith("/list_trips")) {
      data = trips(options);
    }

    return ResponseBody.fromString(
      jsonEncode({"success": error == null, "data": data, "message": error}),
      200,
      headers: {
        Headers.contentTypeHeader: [Headers.jsonContentType],
      },
    );
  }

  @override
  void close({bool force = false}) {}
}

void main() {
  late FakeServer server;

  setUp(() {
    server = FakeServer();
    ApiSession().session.httpClientAdapter = server;
    SharedPreferences.setMockInitialValues({});
  });

  // this has to run first, while the user list is not cached yet
  test('does not cache a failed user list', () async {
    server.listUsersError = "broken";
    await expectLater(ApiSession().listUsers(), throwsA(anything));

    server.listUsersError = null;
    expect(await ApiSession().listUsers(), {1: "Lucas", 2: "Maria"});
  });

  test('ignores case and spaces in the username', () async {
    await ApiSession().login(username: "Lucas ", password: "secret");

    expect(ApiSession().userId, 1);
  });

  test('finds the last trip if it is older than a year', () async {
    // only the request without a time range finds it
    server.trips = (request) => request.queryParameters.containsKey("start")
        ? []
        : [
            {"end": 4200},
          ];

    expect((await ApiSession().lastTrip())["end"], 4200);
  });

  test('sends the actual point in time as UTC', () async {
    final start = DateTime(2026, 3, 1);
    await ApiSession().listTrips(start: start);

    final sent = server.requests.single.queryParameters["start"] as String;
    expect(sent, endsWith('Z'));
    expect(DateTime.parse(sent).isAtSameMomentAs(start), isTrue);
  });
}

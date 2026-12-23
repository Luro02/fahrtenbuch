import 'package:cookie_jar/cookie_jar.dart';
import 'package:dio/dio.dart';
import 'package:dio_cookie_manager/dio_cookie_manager.dart';
import 'package:dio_smart_retry/dio_smart_retry.dart';
import 'package:flutter/foundation.dart' show debugPrint, kIsWeb;
import 'package:shared_preferences/shared_preferences.dart';

import 'package:fahrtenbuch/utils.dart';

typedef UserId = int;
typedef Json = Map<String, dynamic>;

/// An error whose message can be shown to the user.
class ApiException implements Exception {
  final String message;

  const ApiException(this.message);

  @override
  String toString() => message;
}

class ApiSession {
  static final ApiSession _instance = ApiSession._internal();
  static const _userCacheDuration = Duration(minutes: 30);

  final session = Dio(BaseOptions(
    baseUrl: const String.fromEnvironment('API_URL'),
    // the browser only sends the session cookie if this is set
    extra: {"withCredentials": true},
  ));

  UserId _userId = -1;
  String _username = "";

  Map<UserId, String>? _users;
  DateTime _usersFetchedAt = DateTime(0);

  factory ApiSession() => _instance;

  ApiSession._internal() {
    session.interceptors.add(RetryInterceptor(
      dio: session,
      logPrint: debugPrint,
      retryDelays: const [
        Duration(seconds: 1),
        Duration(seconds: 2),
        Duration(seconds: 3),
      ],
    ));

    // Browsers manage cookies themselves. Everywhere else it is enough to keep
    // them in memory, because the app logs in again on every start.
    if (!kIsWeb) {
      session.interceptors.add(CookieManager(CookieJar()));
    }
  }

  String get username => _username;
  UserId get userId => _userId;

  Future<bool> get isLoggedIn async {
    final prefs = await SharedPreferences.getInstance();
    final username = prefs.getString("username");
    final password = prefs.getString("password");

    if (username != null && password != null) {
      await login(username: username, password: password);
    }

    return _userId != -1;
  }

  Future<dynamic> _request(String method, String path,
      {Json? query, Json? body}) async {
    debugPrint("$method $path");

    final Response<dynamic> response;
    try {
      response = await session.request(path,
          queryParameters: query, data: body, options: Options(method: method));
    } on DioException catch (e) {
      debugPrint("Request failed: ${e.message}");
      throw ApiException(e.message ?? "An error occurred");
    }

    if (response.data["success"] == false) {
      throw ApiException(response.data["message"]);
    }

    return response.data["data"];
  }

  Future<dynamic> _get(String path, {Json? query}) =>
      _request("GET", path, query: query);

  Future<dynamic> _post(String path, Json body) =>
      _request("POST", path, body: body);

  /// The server expects timestamps in UTC.
  Json _rangeQuery(DateTime? start, DateTime? end) => {
        if (start != null) "start": start.toUtc().toIso8601String(),
        if (end != null) "end": end.toUtc().toIso8601String(),
      };

  Future<void> _authenticate(String path,
      {required String username, required String password}) async {
    // the server ignores case and surrounding whitespace in usernames
    final name = username.trim().toLowerCase();
    await _post(path, {"username": name, "password": password});

    // the list may not contain a user who has just registered
    _users = null;
    final users = await listUsers();
    _userId = users.entries
        .firstWhere((user) => user.value.toLowerCase() == name,
            orElse: () => throw ApiException("Unknown user: $name"))
        .key;
    _username = name;

    final prefs = await SharedPreferences.getInstance();
    await prefs.setString("username", name);
    await prefs.setString("password", password);
  }

  Future<void> register({required String username, required String password}) =>
      _authenticate("/register", username: username, password: password);

  Future<void> login({required String username, required String password}) =>
      _authenticate("/login", username: username, password: password);

  /// The users rarely change, so successful responses are cached.
  Future<Map<UserId, String>> listUsers() async {
    final cached = _users;
    if (cached != null &&
        DateTime.now().difference(_usersFetchedAt) < _userCacheDuration) {
      return cached;
    }

    final List<dynamic> data = await _get("/list_users");
    _usersFetchedAt = DateTime.now();
    return _users = {for (final [id as int, name as String] in data) id: name};
  }

  Future<String> usernameForId(UserId id) async => (await listUsers())[id]!;

  /// Lists the trips, those with the highest odometer value first.
  Future<List<Json>> listTrips({DateTime? start, DateTime? end}) async {
    final List<dynamic> data =
        await _get("/list_trips", query: _rangeQuery(start, end));
    return data.cast<Json>();
  }

  /// Returns the trip with the highest odometer value, or an empty map if there
  /// is none. A null result would make the loader wait forever.
  Future<Json> lastTrip() async {
    // Usually there is a trip in the last few months, which is a lot cheaper
    // than requesting all trips.
    for (final month in DateHelper.displayDates().values) {
      final (start, end) = DateHelper.monthRange(month);
      final trips = await listTrips(start: start, end: end);
      if (trips.isNotEmpty) {
        return trips.first;
      }
    }

    final trips = await listTrips();
    return trips.isEmpty ? {} : trips.first;
  }

  /// The newest entries of the whole history. Like [lastTrip], this first tries
  /// the last few months.
  Future<List<Json>> _latest(
      Future<List<Json>> Function({DateTime? start, DateTime? end}) list,
      int count) async {
    final result = <Json>[];
    for (final month in DateHelper.displayDates().values) {
      final (start, end) = DateHelper.monthRange(month);
      result.addAll(await list(start: start, end: end));
      if (result.length >= count) return result.sublist(0, count);
    }

    return (await list()).take(count).toList();
  }

  Future<List<Json>> latestTrips(int count) => _latest(listTrips, count);

  Future<List<Json>> latestExpenses(int count) => _latest(listExpenses, count);

  /// Lists the expenses, newest first.
  Future<List<Json>> listExpenses({DateTime? start, DateTime? end}) async {
    final List<dynamic> data =
        await _get("/list_expenses", query: _rangeQuery(start, end));
    return data.cast<Json>();
  }

  Future<void> addExpense(
          {required double amount,
          String? description,
          required List<UserId> users}) =>
      _post("/add_expense", {
        // convert to cents
        "amount": (amount * 100).round(),
        if (description != null) "description": description,
        "users": users,
      });

  Future<void> addTrip(
          {required int start,
          required int end,
          String? description,
          required List<UserId> users}) =>
      _post("/add_trip", {
        "start": start,
        "end": end,
        if (description != null) "description": description,
        "users": users,
      });

  /// The server identifies the trip by [originalEnd]. Changing [start] or [end]
  /// also moves the end of the previous or the start of the next trip.
  Future<void> updateTrip(
          {required int originalEnd,
          int? start,
          int? end,
          required String description,
          required List<UserId> users}) =>
      _post("/update_trip", {
        "original_end": originalEnd,
        if (start != null) "start": start,
        if (end != null) "end": end,
        "description": description,
        "users": users,
      });

  Future<void> updateExpense(
          {required int id,
          double? amount,
          required String description,
          required List<UserId> users}) =>
      _post("/update_expense", {
        "id": id,
        // convert to cents
        if (amount != null) "amount": (amount * 100).round(),
        "description": description,
        "users": users,
      });

  Future<Json> summary({DateTime? start, DateTime? end}) async =>
      await _get("/summary",
          query: {"user": _userId, ..._rangeQuery(start, end)});
}

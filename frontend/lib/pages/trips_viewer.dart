import 'package:material_ui/material_ui.dart';

import 'package:fahrtenbuch/pages/entry_form.dart';
import 'package:fahrtenbuch/pages/trip_form.dart';
import 'package:fahrtenbuch/pages/material_table.dart';
import 'package:fahrtenbuch/utils.dart';
import 'package:fahrtenbuch/api.dart';
import 'package:fahrtenbuch/loader.dart';

class TripsViewer extends StatelessWidget {
  final DateTime start;
  final DateTime end;

  /// Called after the edit page of an entry has been closed.
  final VoidCallback onClosed;

  const TripsViewer(
      {super.key,
      required this.start,
      required this.end,
      required this.onClosed});

  @override
  Widget build(BuildContext context) {
    return Loader(
      load: () => (
        ApiSession().listTrips(start: start, end: end),
        ApiSession().latestTrips(editableEntries),
      ).wait,
      builder: (context, loaded) {
        final (data, latest) = loaded;
        final editableIds = [for (final entry in latest) entry["id"]];

        debugPrint('data: $data');

        return MaterialTable(
          columnWidth: (column) =>
              [96.0, 64.0, 64.0, 48.0, 64.0, 128.0, 64.0][column],
          minColumnWidth: (column) =>
              [96.0, 64.0, 64.0, 48.0, 64.0, 128.0, 64.0][column],
          future: (row) async {
            var currentRow = data[row];
            var userMapping = await ApiSession().listUsers();

            return [
              DateHelper.display(DateTime.parse(currentRow["created_at"])),
              currentRow["start"],
              currentRow["end"],
              currentRow["end"] - currentRow["start"],
              displayMoney(currentRow["price"]),
              currentRow["description"] ?? "",
              currentRow["users"]
                  .map((userId) => userMapping[userId])
                  .join(", ")
            ];
          },
          columns: const [
            "Datum",
            "Start",
            "Ende",
            "Kilometer",
            "Kosten",
            "Beschreibung",
            "Nutzer"
          ],
          numberOfRows: data.length,
          onLongPress: (row) {
            final trip = data[row];
            final editable = editableIds.contains(trip["id"]);
            // the trip before the oldest editable one must stay as it is
            final isOldest = editableIds.length == editableEntries &&
                trip["id"] == editableIds.last;

            openFormPage(context,
                    title: 'Fahrt bearbeiten',
                    form: TripForm(
                        trip: trip,
                        startEditable: editable && !isOldest,
                        endEditable: editable))
                .then((_) => onClosed());
          },
        );
      },
    );
  }
}

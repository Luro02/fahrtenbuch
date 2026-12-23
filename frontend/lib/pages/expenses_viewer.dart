import 'package:material_ui/material_ui.dart';

import 'package:fahrtenbuch/pages/entry_form.dart';
import 'package:fahrtenbuch/pages/expense_form.dart';
import 'package:fahrtenbuch/pages/material_table.dart';
import 'package:fahrtenbuch/utils.dart';
import 'package:fahrtenbuch/api.dart';
import 'package:fahrtenbuch/loader.dart';

class ExpensesViewer extends StatelessWidget {
  final DateTime start;
  final DateTime end;

  /// Called after the edit page of an entry has been closed.
  final VoidCallback onClosed;

  const ExpensesViewer(
      {super.key,
      required this.start,
      required this.end,
      required this.onClosed});

  @override
  Widget build(BuildContext context) {
    return Loader(
      load: () => (
        ApiSession().listExpenses(start: start, end: end),
        ApiSession().latestExpenses(editableEntries),
      ).wait,
      builder: (context, loaded) {
        final (data, latest) = loaded;
        final editableIds = [for (final entry in latest) entry["id"]];

        debugPrint('data: $data');
        return MaterialTable(
          future: (row) async {
            var currentRow = data[row];
            var userMapping = await ApiSession().listUsers();

            return [
              DateHelper.display(DateTime.parse(currentRow["created_at"])),
              displayMoney(currentRow["amount"]),
              currentRow["description"] ?? "",
              currentRow["users"]
                  .map((userId) => userMapping[userId])
                  .join(", ")
            ];
          },
          columns: const ["Datum", "Betrag", "Beschreibung", "Nutzer"],
          numberOfRows: data.length,
          onLongPress: (row) => openFormPage(context,
                  title: 'Ausgabe bearbeiten',
                  form: ExpenseForm(
                      expense: data[row],
                      amountEditable: editableIds.contains(data[row]["id"])))
              .then((_) => onClosed()),
        );
      },
    );
  }
}

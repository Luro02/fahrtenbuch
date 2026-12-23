import 'package:material_ui/material_ui.dart';

import 'package:fahrtenbuch/utils.dart';

class MonthSelector extends StatefulWidget {
  final void Function(DateTime, DateTime) onChanged;

  const MonthSelector({super.key, required this.onChanged});

  @override
  State<MonthSelector> createState() => _MonthSelectorState();
}

class _MonthSelectorState extends State<MonthSelector> {
  DateTime currentMonth = DateHelper.displayDates().values.first;

  @override
  Widget build(BuildContext context) {
    return DropdownButton<DateTime>(
      value: currentMonth,
      menuMaxHeight: 200,
      // otherwise the button stays highlighted after the menu closed
      focusColor: Colors.transparent,
      items: DateHelper.displayDates().entries.map((entry) {
        return DropdownMenuItem(
          value: entry.value,
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16),
            child: Text(entry.key),
          ),
        );
      }).toList(),
      onChanged: (value) {
        var range = DateHelper.monthRange(value!);
        setState(() {
          currentMonth = range.$1;
        });
        widget.onChanged(range.$1, range.$2);
      },
    );
  }
}

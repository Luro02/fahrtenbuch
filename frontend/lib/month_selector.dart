import 'package:material_ui/material_ui.dart';

import 'package:dropdown_button2/dropdown_button2.dart';

import 'package:fahrtenbuch/utils.dart';

class MonthSelector extends StatefulWidget {
  final void Function(DateTime, DateTime) onChanged;

  const MonthSelector({super.key, required this.onChanged});

  @override
  State<MonthSelector> createState() => _MonthSelectorState();
}

class _MonthSelectorState extends State<MonthSelector> {
  final currentMonth =
      ValueNotifier<DateTime?>(DateHelper.displayDates().values.first);

  final focusNode = FocusNode();

  @override
  void dispose() {
    focusNode.dispose();
    currentMonth.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return DropdownButton2<DateTime>(
      focusNode: focusNode,
      // otherwise the button stays highlighted after the menu closed
      onMenuStateChange: (isOpen) {
        if (!isOpen) focusNode.unfocus();
      },
      // the app bar leaves less than the default height, which shifts the label
      buttonStyleData: const ButtonStyleData(height: 36),
      dropdownStyleData: const DropdownStyleData(
        maxHeight: 200,
      ),
      menuItemStyleData: const MenuItemStyleData(
        padding: EdgeInsets.zero,
      ),
      items: DateHelper.displayDates().entries.map((entry) {
        String label = entry.key;
        DateTime value = entry.value;
        return DropdownItem(
          value: value,
          onTap: () {
            debugPrint("Tapped on $value");
            var range = DateHelper.monthRange(value);
            currentMonth.value = range.$1;
            widget.onChanged(range.$1, range.$2);
          },
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16),
            child: Text(label),
          ),
        );
      }).toList(),
      valueListenable: currentMonth,
      // this needs to be added, otherwise the dropdown is disabled
      onChanged: (value) {},
    );
  }
}

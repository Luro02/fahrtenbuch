import 'package:material_ui/material_ui.dart';

import 'package:flutter_form_builder/flutter_form_builder.dart';
import 'package:form_builder_validators/form_builder_validators.dart';
import 'package:dropdown_button2/dropdown_button2.dart';

import 'package:fahrtenbuch/api.dart';
import 'package:fahrtenbuch/loader.dart';
import 'package:fahrtenbuch/utils.dart';

/// Shows a form on its own page, which can be closed without saving.
Future<void> openFormPage(BuildContext context,
        {required String title, required Widget form}) =>
    Navigator.push<void>(
        context,
        PageRouteBuilder(
            fullscreenDialog: true,
            transitionDuration: Duration.zero,
            reverseTransitionDuration: Duration.zero,
            pageBuilder: (context, animation1, animation2) => Scaffold(
                  appBar: AppBar(
                    title: Text(title),
                    centerTitle: false,
                    leading: IconButton(
                      icon: const Icon(Icons.close),
                      onPressed: () => Navigator.of(context).pop(),
                    ),
                  ),
                  body: form,
                )));

/// The parts shared by the forms for trips and expenses: a description, the
/// involved users and a button that saves the entry and closes the page.
class EntryForm extends StatefulWidget {
  final String descriptionLabel;

  /// The values of an existing entry, if one is being edited.
  final String? initialDescription;
  final List<UserId>? initialUsers;

  /// The space between the fields.
  final double spacing;

  /// The fields that are specific to the kind of entry.
  final List<Widget> children;

  /// Saves the entry. The values contain those of the [children] and an
  /// optional `description`.
  final Future<void> Function(Map<String, dynamic> values, List<UserId> users)
      onSave;

  const EntryForm({
    super.key,
    required this.descriptionLabel,
    required this.spacing,
    required this.children,
    required this.onSave,
    this.initialDescription,
    this.initialUsers,
  });

  @override
  State<EntryForm> createState() => _EntryFormState();
}

class _EntryFormState extends State<EntryForm> {
  final _formKey = GlobalKey<FormBuilderState>();
  final _driverKey = GlobalKey<SelectDriverState>();
  bool _saving = false;

  Future<void> _save() async {
    // an error from the last attempt would otherwise keep the form invalid
    _formKey.currentState?.fields['description']
        ?.validate(clearCustomError: true);

    // check that the form data is valid:
    if (!(_formKey.currentState?.saveAndValidate() ?? false)) {
      // not valid, so we can't submit the form
      return;
    }

    final users = _driverKey.currentState?.selectedItems ?? [];
    if (users.isEmpty) {
      _showError("Es muss mindestens eine Person ausgewählt werden!");
      return;
    }

    // disables the button, so the entry can not be saved twice
    setState(() => _saving = true);
    try {
      await widget.onSave(_formKey.currentState!.value, users);
      // close the dialog
      if (mounted) Navigator.pop(context);
    } catch (error) {
      if (!mounted) return;
      setState(() => _saving = false);
      _showError('$error');
    }
  }

  void _showError(String message) {
    _formKey.currentState?.fields['description']?.invalidate(message);
  }

  @override
  Widget build(BuildContext context) {
    final fields = [
      ...widget.children,
      FormBuilderTextField(
        name: 'description',
        initialValue: widget.initialDescription,
        decoration: InputDecoration(
          labelText: widget.descriptionLabel,
          border: const OutlineInputBorder(),
        ),
        // an existing description may stay as it is, even if it is short
        validator: (value) => value == widget.initialDescription
            ? null
            : FormBuilderValidators.minLength<String>(3,
                checkNullOrEmpty: false)(value),
      ),
      SelectDriver(key: _driverKey, initialUsers: widget.initialUsers),
    ];

    // Fully traverse this component group before moving on
    return FocusTraversalGroup(
      child: Card(
        margin: EdgeInsets.zero,
        elevation: 0,
        color: Theme.of(context)
            .colorScheme
            .surfaceContainerHighest
            .withValues(alpha: 0.3),
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 20.0),
          child: Center(
            child: FormBuilder(
              key: _formKey,
              child: Column(
                spacing: widget.spacing,
                children: [
                  for (final field in fields)
                    Padding(
                      padding:
                          const EdgeInsets.symmetric(horizontal: largeSpacing),
                      child: field,
                    ),
                  FilledButton.tonal(
                    onPressed: _saving ? null : _save,
                    child: const Text('Speichern'),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class SelectDriver extends StatefulWidget {
  /// Selected at the start. Defaults to the logged in user.
  final List<UserId>? initialUsers;

  const SelectDriver({super.key, this.initialUsers});

  @override
  State<SelectDriver> createState() => SelectDriverState();
}

class SelectDriverState extends State<SelectDriver> {
  late final List<UserId> selectedItems = [
    ...widget.initialUsers ?? [ApiSession().userId]
  ];
  late final _lastSelected = ValueNotifier<int?>(selectedItems.last);

  @override
  void dispose() {
    _lastSelected.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Loader(
        load: ApiSession().listUsers,
        builder: (context, data) {
          Map<UserId, String> users = data;

          return DropdownButtonFormField2<int>(
            menuItemStyleData: const MenuItemStyleData(
              padding: EdgeInsets.zero,
            ),
            dropdownStyleData: const DropdownStyleData(
              maxHeight: 200,
            ),
            items: users.entries.map((entry) {
              String label = entry.value;
              int value = entry.key;
              return DropdownItem(
                  value: value,
                  //disable default onTap to avoid closing menu when selecting an item
                  enabled: false,
                  child: StatefulBuilder(builder: (context, menuSetState) {
                    final isSelected = selectedItems.contains(value);

                    return CheckboxListTile(
                      tristate: false,
                      value: isSelected,
                      title: Text(label),
                      onChanged: (shouldEnable) {
                        isSelected
                            ? selectedItems.remove(value)
                            : selectedItems.add(value);
                        _lastSelected.value =
                            selectedItems.isEmpty ? null : selectedItems.last;
                        //This rebuilds the StatefulWidget to update the button's text
                        setState(() {});
                        //This rebuilds the dropdownMenu Widget to update the check mark
                        menuSetState(() {});
                      },
                    );
                  }));
            }).toList(),
            //Use last selected item as the current value so if we've limited menu height, it scroll to last item.
            valueListenable: _lastSelected,
            // this needs to be added, otherwise the dropdown is disabled
            onChanged: (value) {},
            selectedItemBuilder: (context) {
              return users.entries
                  .map(
                    (item) => Text(
                      selectedItems.map((id) => users[id]).join(', '),
                      style: Theme.of(context).inputDecorationTheme.hintStyle,
                      maxLines: 1,
                      textAlign: TextAlign.end,
                    ),
                  )
                  .toList();
            },
            decoration: const InputDecoration(
              labelText: 'Beteiligte',
              border: OutlineInputBorder(),
            ),
          );
        });
  }
}

import 'package:material_ui/material_ui.dart';

import 'package:flutter_form_builder/flutter_form_builder.dart';
import 'package:form_builder_validators/form_builder_validators.dart';

import 'package:fahrtenbuch/api.dart';
import 'package:fahrtenbuch/loader.dart';
import 'package:fahrtenbuch/pages/entry_form.dart';
import 'package:fahrtenbuch/utils.dart';

class TripForm extends StatelessWidget {
  /// The trip to edit. A new trip is created if this is null.
  final Json? trip;

  /// Whether the odometer values of the edited trip can be changed. Changing
  /// them also changes the previous or next trip.
  final bool startEditable;
  final bool endEditable;

  const TripForm(
      {super.key,
      this.trip,
      this.startEditable = true,
      this.endEditable = true});

  @override
  Widget build(BuildContext context) {
    final trip = this.trip;

    return EntryForm(
      descriptionLabel: 'Zweck der Fahrt',
      spacing: smallColDivider.height!,
      initialDescription: trip?['description'],
      initialUsers: trip == null ? null : List<UserId>.from(trip['users']),
      onSave: (values, users) {
        final start = int.parse(values["start"]);
        final end = int.parse(values["end"]);

        if (trip == null) {
          return ApiSession().addTrip(
              start: start,
              end: end,
              description: values["description"],
              users: users);
        }

        return ApiSession().updateTrip(
            originalEnd: trip['end'],
            start: startEditable ? start : null,
            end: endEditable ? end : null,
            // an empty description removes the previous one
            description: values["description"] ?? "",
            users: users);
      },
      children: [
        // TODO: think of good navigation emojis, the arrow |-> for start and <-| was very good as well
        // For start it was called "Icons.start"
        if (trip == null)
          Loader(
              load: ApiSession().lastTrip,
              builder: (context, lastTrip) => _startField(context,
                  initialValue: lastTrip['end']?.toString() ?? '0'))
        else
          _startField(context,
              initialValue: '${trip['start']}', editable: startEditable),
        FormBuilderTextField(
          name: 'end',
          initialValue: trip?['end'].toString(),
          enabled: trip == null || endEditable,
          decoration: InputDecoration(
            prefixIcon: const Icon(Icons.pin_drop),
            labelText: 'Kilometerstand Nachher',
            helperText: trip == null || !endEditable
                ? null
                : 'Eine Änderung passt auch die nächste Fahrt an',
            border: const OutlineInputBorder(),
          ),
          keyboardType: TextInputType.number,
          validator: FormBuilderValidators.compose([
            FormBuilderValidators.required(),
            FormBuilderValidators.integer(),
          ]),
        ),
      ],
    );
  }

  /// The start of a new trip is given by the previous one.
  Widget _startField(BuildContext context,
      {required String initialValue, bool editable = false}) {
    return FormBuilderTextField(
      name: 'start',
      style: Theme.of(context).textTheme.bodyLarge,
      decoration: InputDecoration(
        prefixIcon: const Icon(Icons.house),
        labelText: 'Kilometerstand Vorher',
        helperText:
            editable ? 'Eine Änderung passt auch die vorherige Fahrt an' : null,
        border: const OutlineInputBorder(),
      ),
      initialValue: initialValue,
      keyboardType: TextInputType.number,
      enabled: editable,
      validator: FormBuilderValidators.compose([
        FormBuilderValidators.required(),
        FormBuilderValidators.integer(),
      ]),
    );
  }
}

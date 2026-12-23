import 'package:material_ui/material_ui.dart';

import 'package:flutter_form_builder/flutter_form_builder.dart';
import 'package:form_builder_validators/form_builder_validators.dart';

import 'package:fahrtenbuch/api.dart';
import 'package:fahrtenbuch/loader.dart';
import 'package:fahrtenbuch/pages/entry_form.dart';
import 'package:fahrtenbuch/utils.dart';

class TripForm extends StatelessWidget {
  const TripForm({super.key});

  @override
  Widget build(BuildContext context) {
    return EntryForm(
      descriptionLabel: 'Zweck der Fahrt',
      spacing: smallColDivider.height!,
      onSave: (values, users) => ApiSession().addTrip(
          start: int.parse(values["start"]),
          end: int.parse(values["end"]),
          description: values["description"],
          users: users),
      children: [
        // TODO: think of good navigation emojis, the arrow |-> for start and <-| was very good as well
        // For start it was called "Icons.start"
        Loader(
            load: ApiSession().lastTrip,
            builder: (context, lastTrip) {
              return FormBuilderTextField(
                name: 'start',
                style: Theme.of(context).textTheme.bodyLarge,
                decoration: const InputDecoration(
                  prefixIcon: Icon(Icons.house),
                  labelText: 'Kilometerstand Vorher',
                  border: OutlineInputBorder(),
                ),
                initialValue: lastTrip['end']?.toString() ?? '0',
                keyboardType: TextInputType.number,
                enabled: false,
                validator: FormBuilderValidators.compose([
                  FormBuilderValidators.numeric(),
                ]),
              );
            }),
        FormBuilderTextField(
          name: 'end',
          decoration: const InputDecoration(
            prefixIcon: Icon(Icons.pin_drop),
            labelText: 'Kilometerstand Nachher',
            border: OutlineInputBorder(),
          ),
          keyboardType: TextInputType.number,
          validator: FormBuilderValidators.compose([
            FormBuilderValidators.required(),
            FormBuilderValidators.numeric(),
          ]),
        ),
      ],
    );
  }
}

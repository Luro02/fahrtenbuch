import 'package:material_ui/material_ui.dart';
import 'package:flutter_form_builder/flutter_form_builder.dart';
import 'package:form_builder_validators/form_builder_validators.dart';

import 'package:fahrtenbuch/api.dart';
import 'package:fahrtenbuch/pages/entry_form.dart';

double? tryParseAmount(String amount) {
  num? numValue = num.tryParse(amount.toString().trim().replaceFirst(',', '.'));

  return numValue?.toDouble();
}

class ExpenseForm extends StatelessWidget {
  const ExpenseForm({super.key});

  String? moneyValidator<T>(T? value) {
    double? numValue = tryParseAmount(value.toString());

    if (numValue == null) {
      return "Bitte geben Sie eine ganze Zahl ein!";
    }

    if (numValue <= 0.0) {
      return "Der Betrag muss größer als 0 sein!";
    }

    return null;
  }

  @override
  Widget build(BuildContext context) {
    return EntryForm(
      descriptionLabel: 'Beschreibung',
      spacing: 10,
      onSave: (values, users) => ApiSession().addExpense(
          amount: tryParseAmount(values["amount"])!,
          description: values["description"],
          users: users),
      children: [
        FormBuilderTextField(
          name: 'amount',
          decoration: const InputDecoration(
            prefixIcon: Icon(Icons.euro_sharp),
            labelText: 'Betrag',
            border: OutlineInputBorder(),
          ),
          keyboardType: TextInputType.number,
          validator: FormBuilderValidators.compose([
            FormBuilderValidators.required(),
            moneyValidator,
          ]),
        ),
      ],
    );
  }
}

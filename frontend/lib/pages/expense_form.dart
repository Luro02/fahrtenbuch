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
  /// The expense to edit. A new expense is created if this is null.
  final Json? expense;

  /// Whether the amount of the edited expense can be changed.
  final bool amountEditable;

  const ExpenseForm({super.key, this.expense, this.amountEditable = true});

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
    final expense = this.expense;

    return EntryForm(
      descriptionLabel: 'Beschreibung',
      spacing: 10,
      initialDescription: expense?['description'],
      initialUsers:
          expense == null ? null : List<UserId>.from(expense['users']),
      onSave: (values, users) {
        final amount = tryParseAmount(values["amount"])!;

        if (expense == null) {
          return ApiSession().addExpense(
              amount: amount, description: values["description"], users: users);
        }

        return ApiSession().updateExpense(
            id: expense['id'],
            amount: amountEditable ? amount : null,
            // an empty description removes the previous one
            description: values["description"] ?? "",
            users: users);
      },
      children: [
        FormBuilderTextField(
          name: 'amount',
          enabled: expense == null || amountEditable,
          initialValue: expense == null
              ? null
              : (expense['amount'] / 100).toStringAsFixed(2),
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

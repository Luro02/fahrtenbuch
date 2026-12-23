import 'package:material_ui/material_ui.dart';
import 'package:flutter_form_builder/flutter_form_builder.dart';
import 'package:form_builder_validators/form_builder_validators.dart';

import 'package:fahrtenbuch/hyper_text.dart';
import 'package:fahrtenbuch/utils.dart';
import 'package:fahrtenbuch/api.dart';

class LoginPage extends StatefulWidget {
  final Widget Function(BuildContext context) onLoginSuccess;

  const LoginPage({super.key, required this.onLoginSuccess});

  @override
  State<LoginPage> createState() => _LoginPageState();
}

class _LoginPageState extends State<LoginPage> {
  final _formKey = GlobalKey<FormBuilderState>();

  /// True while logging in with the saved credentials.
  bool _restoring = true;

  /// True if the saved credentials were accepted.
  bool _restored = false;

  /// True while logging in with the credentials from the form.
  bool _loading = false;

  String? _error;

  @override
  void initState() {
    super.initState();
    _restoreLogin();
  }

  Future<void> _restoreLogin() async {
    var restored = false;
    String? error;
    try {
      restored = await ApiSession().isLoggedIn;
    } catch (e) {
      // the form is shown, so different credentials can be entered
      error = '$e';
    }

    if (mounted) {
      setState(() {
        _restoring = false;
        _restored = restored;
        _error = error;
      });
    }
  }

  Future<void> _submit(
      Future<void> Function(
              {required String username, required String password})
          authenticate) async {
    // check that the form data is valid:
    if (!(_formKey.currentState?.saveAndValidate() ?? false)) {
      // not valid, so we can't submit the form
      return;
    }

    // if it is, we can access the form data:
    Map<String, dynamic> data = _formKey.currentState!.value;

    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      await authenticate(
          username: data["username"], password: data["password"]);
    } catch (e) {
      if (mounted) {
        setState(() {
          _loading = false;
          _error = '$e';
        });
      }
      return;
    }

    if (mounted) {
      await Navigator.pushReplacement<void, void>(
        context,
        MaterialPageRoute<void>(builder: widget.onLoginSuccess),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    // skip login if already logged in
    if (_restored) {
      return widget.onLoginSuccess(context);
    }

    if (_restoring) {
      return const Scaffold(body: Center(child: CircularProgressIndicator()));
    }

    final validator = FormBuilderValidators.compose<String>([
      FormBuilderValidators.required(),
      FormBuilderValidators.minLength(5),
    ]);

    return Scaffold(
      body: Center(
        // the form stays usable if the screen is too small for it
        child: SingleChildScrollView(
          child: FormBuilder(
            key: _formKey,
            child: Column(
              children: [
                Padding(
                    padding:
                        const EdgeInsets.symmetric(horizontal: largeSpacing),
                    child: FormBuilderTextField(
                      name: 'username',
                      decoration: const InputDecoration(
                        labelText: 'Benutzername',
                        border: OutlineInputBorder(),
                      ),
                      validator: validator,
                    )),
                smallColDivider,
                Padding(
                    padding:
                        const EdgeInsets.symmetric(horizontal: largeSpacing),
                    child: FormBuilderTextField(
                      name: 'password',
                      decoration: const InputDecoration(
                        labelText: 'Passwort',
                        border: OutlineInputBorder(),
                      ),
                      obscureText: true,
                      validator: validator,
                    )),
                smallColDivider,
                if (_error case final error?) ...[
                  Padding(
                    padding:
                        const EdgeInsets.symmetric(horizontal: largeSpacing),
                    child: Text(
                      error,
                      style:
                          TextStyle(color: Theme.of(context).colorScheme.error),
                    ),
                  ),
                  smallColDivider,
                ],
                if (_loading)
                  const CircularProgressIndicator()
                else
                  Row(
                    mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                    children: [
                      FilledButton.tonal(
                        onPressed: () => _submit(ApiSession().login),
                        child: const Text('Anmelden'),
                      ),
                      rowDivider,
                      HyperText(
                        text: "Registrieren",
                        onTap: () => _submit(ApiSession().register),
                      ),
                    ],
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

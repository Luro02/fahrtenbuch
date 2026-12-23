import 'package:material_ui/material_ui.dart';

/// Loads data once and builds a widget with it.
///
/// Unlike a [FutureBuilder] with a future created in the build method, this
/// does not load the data again on every rebuild. To force a reload, give the
/// widget a different [key].
class Loader<T> extends StatefulWidget {
  final Future<T> Function() load;
  final Widget Function(BuildContext context, T data) builder;

  const Loader({super.key, required this.load, required this.builder});

  @override
  State<Loader<T>> createState() => _LoaderState<T>();
}

class _LoaderState<T> extends State<Loader<T>> {
  late Future<T> _future = widget.load();

  @override
  Widget build(BuildContext context) {
    return FutureBuilder<T>(
      future: _future,
      builder: (context, snapshot) {
        if (snapshot.connectionState != ConnectionState.done) {
          return const Center(child: CircularProgressIndicator());
        }

        if (snapshot.hasError) {
          return Center(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Text('${snapshot.error}'),
                TextButton(
                  onPressed: () => setState(() {
                    _future = widget.load();
                  }),
                  child: const Text('Erneut versuchen'),
                ),
              ],
            ),
          );
        }

        return widget.builder(context, snapshot.data as T);
      },
    );
  }
}

// NodeCare fork (modified from RustDesk, AGPL-3.0) — #2151 r4.
//
// The technician application only connects OUT (`conn-type=outgoing`) and upstream hides the ID board in that mode.
// The clinic authorizes exactly ONE code (the `my_id` this computer sends at login), so the technician has to see
// it and copy it into the Central de Suporte. It is the same value the engine sends: `mainGetMyId` reads the id of
// the local configuration, which in outgoing-only mode is never re-negotiated with the ID server.
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_hbb/common.dart';
import 'package:get/get.dart';

class NodecareCodigoDoComputador extends StatelessWidget {
  const NodecareCodigoDoComputador({Key? key}) : super(key: key);

  @override
  Widget build(BuildContext context) {
    final model = gFFI.serverModel;
    final corDoRotulo =
        Theme.of(context).textTheme.titleLarge?.color?.withOpacity(0.5);
    return Container(
      margin: const EdgeInsets.only(left: 20, right: 11, top: 6, bottom: 6),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Container(
            width: 2,
            height: 96,
            decoration: const BoxDecoration(color: MyTheme.accent),
          ).marginOnly(top: 5),
          Expanded(
            child: Padding(
              padding: const EdgeInsets.only(left: 7),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'Código deste computador',
                    style: TextStyle(fontSize: 14, color: corDoRotulo),
                  ).marginOnly(top: 5),
                  TextFormField(
                    controller: model.serverId,
                    readOnly: true,
                    decoration: const InputDecoration(
                      border: InputBorder.none,
                      contentPadding: EdgeInsets.only(top: 10, bottom: 10),
                    ),
                    style: const TextStyle(fontSize: 22),
                  ),
                  Row(
                    children: [
                      OutlinedButton.icon(
                        icon: const Icon(Icons.copy, size: 14),
                        label: const Text('Copiar'),
                        onPressed: () {
                          Clipboard.setData(
                              ClipboardData(
                                  text: model.serverId.text.replaceAll(' ', '')));
                          showToast('Código copiado');
                        },
                      ),
                    ],
                  ),
                  Text(
                    'Informe este código na Central de Suporte, em "Seu computador".',
                    overflow: TextOverflow.clip,
                    style: Theme.of(context).textTheme.bodySmall,
                  ).marginOnly(top: 6),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}

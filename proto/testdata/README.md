# Tramas de referencia

Las leen las pruebas de Rust y de Kotlin, para comprobar que ambos entienden los mismos bytes. El `.json` es la fuente. Para regenerar los `.binpb`, desde `proto/`:

```sh
buf convert --type smokechat.v1.ClientFrame --from testdata/client_send_message.json --to testdata/client_send_message.binpb
buf convert --type smokechat.v1.ServerFrame --from testdata/server_event_deleted.json --to testdata/server_event_deleted.binpb
```

Una trama ya publicada no se modifica: si cambia el esquema, se añade otra.

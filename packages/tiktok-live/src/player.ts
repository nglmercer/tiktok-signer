// The live player's transport, transcribed once.
//
// The query-building half lives in `transport-query.ts` so runtime-neutral callers — including edge
// workers — share the exact serializer without importing Node or protobuf support. This module keeps
// the two protobuf frames the socket exchanges.
//
// Nothing here is invented. Every value is read out of the player's own chunk, and
// `player-audit.mjs` re-reads them from the shipped app on demand and fails when they move. The
// frame schemas are generated from the same protobuf definitions used by the SDK.

import { create, toBinary } from '@bufbuild/protobuf';

import {
  IDENTITY,
  LIVE_ID,
  type Identity,
} from './transport-query.js';
import {
  HeartBeatMessageSchema,
  WebcastImEnterRoomMessageSchema,
  WebcastPushFrameSchema,
} from './gen/webcast/synthetic_proto_pb.js';

export {
  AID,
  APP_NAME,
  COMPRESSION,
  CONFIG_VERSION_CODE,
  HEARTBEAT_MS,
  IDENTITY,
  LIVE_ID,
  PATH,
  SDK_VERSION_CODE,
  SOCKET_HOST,
  UPDATE_VERSION_CODE,
  browserBlock,
  serialize,
  socketConfig,
  socketQuery,
  socketUrl,
  strip,
  withDefaults,
} from './transport-query.js';
export type {
  BrowserBlockOptions,
  Compression,
  Identity,
  QueryPrimitive,
  QueryValue,
  SocketConfig,
  SocketConfigOptions,
} from './transport-query.js';

/// `payload_type` values on a `PushFrame`.
export const FRAME_TYPE = Object.freeze({
  enterRoom: 'im_enter_room',
  previewRoom: 'im_preview_room',
  heartbeat: 'hb',
  ack: 'ack',
});

/// `payload_encoding`: protobuf, for every frame this module builds.
const PAYLOAD_ENCODING_PB = 'pb';

function bytes(value: string | ArrayBuffer | ArrayBufferView): Uint8Array {
  if (typeof value === 'string') return Buffer.from(value, 'utf8');
  if (value instanceof ArrayBuffer) return new Uint8Array(value);
  return new Uint8Array(value.buffer, value.byteOffset, value.byteLength);
}

function nonNegativeInt64(value: string): bigint {
  const integer = BigInt(value);
  if (integer < 0n) throw new RangeError('protobuf int64 values must be non-negative');
  return integer;
}

/// Wrap a payload in the `PushFrame` the socket expects.
///
/// `logId` is echoed back on an acknowledgement so the server can match it to the frame it sent;
/// frames the client originates leave it at zero, which is what the SDK does.
export function pushFrame(
  payloadType: string,
  payload: string | ArrayBuffer | ArrayBufferView,
  { logId = 0n }: { logId?: bigint } = {},
): Buffer {
  if (logId < 0n) throw new RangeError('protobuf int64 values must be non-negative');
  const frame = create(WebcastPushFrameSchema, {
    logId,
    payloadEncoding: PAYLOAD_ENCODING_PB,
    payloadType,
    payload: bytes(payload),
  });
  return Buffer.from(toBinary(WebcastPushFrameSchema, frame));
}

/// The frame that makes the server start pushing. Without it a healthy socket stays silent.
export function enterRoomFrame({
  roomId,
  identity = IDENTITY.audience,
  liveId = LIVE_ID,
}: { roomId: string; identity?: Identity; liveId?: string }): Buffer {
  const message = create(WebcastImEnterRoomMessageSchema, {
    roomId: nonNegativeInt64(roomId),
    liveId: nonNegativeInt64(liveId),
    identity,
    // Proto3 serialization omits these defaults. The server observes the same decoded values,
    // and no protocol evidence requires presence for either field.
    cursor: '',
    accountType: 0n,
    filterWelcomeMsg: '0',
  });
  return pushFrame(FRAME_TYPE.enterRoom, toBinary(WebcastImEnterRoomMessageSchema, message));
}

/// The application keepalive. The socket closes without it; protocol pings are not answered.
export function heartbeatFrame(roomId: string): Buffer {
  const message = create(HeartBeatMessageSchema, { roomId: nonNegativeInt64(roomId) });
  return pushFrame(FRAME_TYPE.heartbeat, toBinary(HeartBeatMessageSchema, message));
}

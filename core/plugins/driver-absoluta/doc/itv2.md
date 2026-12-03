# Message format

## Frame

send 126 // (0x7E) start of frame

for each byte in data {
  if byte in [125, 126, 127] {
    send 125 (0x7D) // frame escape
    send (byte - 125) // 125 => 0, 126 => 1, 127 => 2
  } else {
    send byte
  }
}

send 127 // (0x7F) end of frame

## AES

AESEncoder/Decoder => only if attr is set

## Data encoder

s := data len + 2
if s < 4 || i s 32767 {
  throw invalid len
}

if s < 127 {
  write (byte)s
} else {
  write (big endian short)(s | 0x8000)
}

write data...

crc = compute crc16(written size + data)

write (big endian short)crc

## Transport layer

++seq num (if > 255 => 1)
send (byte)seq num
send (byte)remote seq num

## Multiple packets decoder

// read only, no write
if start of packet (big endian short) == 1571 {
  while more data {
    read size on one or 2 bytes // read 1 byte, if < 128 OK, else read 2 bytes & ~0x8000
    read msg of size
  }
}

## Command

write (big endian short)command number
if command with app seq {
  ++app seq (if > 255 => 1)
  write (byte) add seq
}
write command fields

# Handshake

## OpenSession

send struct
recv struct

with app seq => seems to match response with seq number (like transaction id)
command 1546

encryption type must be undefined locally or must match remote

  deviceTypeOrVendorID = u8;  
  deviceId = u16;  
  softwareVersion = DscString.newBCDString(2);
  protocolVersion = DscString.newBCDString(2);
  txSize = u16;  
  rxSize = u16;  
  unused = u16(1);  
  encryptionType = u16(1)

## RequestAccess

send struct
recv struct

with app seq => seems to match response with seq number (like transaction id)
command 1550

identifier bcd encoded
send : "00000000"
if encryption : ????

rec => set peer info identifier
if encryption : ????

## SoftwareVersion

send struct
recv struct

command 1549

BCD string 11 chars
send "35 00 00 1E 02 03 00 00 01 03 01"
recv => set peer info softare version

# Normal

## RequestedReadingHandler

??

## WritingHandler

Seems to handle add seq + lot of unclear things

## TextNotificationHandler

command 513

  private final DscNumber format = new DscNumber(1, false);
  private final DscVariableBytes message = new DscVariableBytes();

  protected List<DscSerializable> getFields() {
    return (List<DscSerializable>)ImmutableList.of(this.format, this.message);
  }

=> DscCharsets.fromDataFormat

## UserPartitionAssignmentConfigurationHandler

command 1909

  private final DscVariableBytes userNumberStart = new DscVariableBytes();
  private final DscVariableBytes numberOfUsers = new DscVariableBytes();
  private final DscNumber numberOfBytes = DscNumber.newUnsignedNum(1);
  private final DscArray<DscBitMask> partitionAssignments = new DscArray<>(this);

  protected List<DscSerializable> getFields() {
    return (List<DscSerializable>)ImmutableList.of(this.userNumberStart, this.numberOfUsers, this.numberOfBytes, this.partitionAssignments);
  }

## TroubleDetailNotificationHandler

command 2083

  private final DscArray<Trouble> troubles = new DscArray<>(this);
  
  protected List<DscSerializable> getFields() {
    return (List<DscSerializable>)ImmutableList.of(this.troubles);
  }

  public static class Trouble extends DscStruct {
    private final DscVariableBytes deviceModuleType = new DscVariableBytes();
    private final DscVariableBytes troubleType = new DscVariableBytes();
    private final DscVariableBytes deviceModuleNumber = new DscVariableBytes();
    private final DscNumber status = DscNumber.newUnsignedNum(1);
    
    protected List<DscSerializable> getFields() {
      return (List<DscSerializable>)ImmutableList.of(this.deviceModuleType, this.troubleType, this.deviceModuleNumber, this.status);
    }
    
    public int getDeviceModuleType() {
      return this.deviceModuleType.toPositiveInt();
    }
    
    public int getTroubleType() {
      return this.troubleType.toPositiveInt();
    }
    
    public int getDeviceModuleNumber() {
      return this.deviceModuleNumber.toPositiveInt();
    }
    
    public int getStatus() {
      return this.status.toInt();
    }
  }

---

  private static final Integer ZONE_DEVICE = Integer.valueOf(1);
  
      TroubleDetailNotification troubleDetailNotification = (TroubleDetailNotification)paramObject;
      List<TroubleDetailNotification.Trouble> list = troubleDetailNotification.getTroubles();
      ArrayList<Quartet> arrayList = new ArrayList(list.size());
      for (TroubleDetailNotification.Trouble trouble : list) {
        arrayList.add(Quartet.with(Integer.valueOf(trouble.getDeviceModuleType()), Integer.valueOf(trouble.getTroubleType()), Integer.valueOf(trouble.getDeviceModuleNumber()), Integer.valueOf(trouble.getStatus())));
        if (ZONE_DEVICE.equals(Integer.valueOf(trouble.getDeviceModuleType())))
          paramChannelHandlerContext.fireChannelRead(new NewValue((Message)Message.ZONE_STATUS_CHANGED, (V)Integer.valueOf(trouble.getDeviceModuleNumber()))); 
      } 
      paramChannelHandlerContext.fireChannelRead(new NewValue((Message)Message.TROUBLE_DETAIL_NOTIFICATION, (V)arrayList));

!!! ZONE_STATUS_CHANGED !!!

## MiscNotificationHandler

PARTITION_STATUS_NOTIFICATIONS = 
  ArmingDisarmingNotification.class,       // command 562
  ArmingPreAlertNotification.class,        // command 563
  EntryDelayNotification.class,            // command 561
  ExitDelayNotification.class,             // command 560
  MiscellaneousPreAlertNotification.class, // command 573
  PartitionAlarmMemoryNotification.class,  // command 572
  PartitionQuickExitNotification.class,    // command 568
  PartitionReadyStatusNotification.class   // command 569

  private final DscVariableBytes partitionNumber = new DscVariableBytes();
  
  protected final List<DscSerializable> getRequestFields() {
    return (List<DscSerializable>)ImmutableList.of(this.partitionNumber);
  }


LifeStyleZoneStatus
command 528

  private final DscVariableBytes zoneNumber = new DscVariableBytes();
  
  protected List<DscSerializable> getFields() {
    return (List<DscSerializable>)ImmutableList.of(this.zoneNumber);
  }

AccessLevelLeadInOut
command 1026

## EndSession

command 1547

## Unknown command 544

75 41 175 70
75 73 175 70
75 105 175 70
75 137 175 70
75 169 175 70
75 201 175 70
75 233 175 70
76 9 175 70
76 41 175 70
76 73 175 70
76 105 175 70

+32
every minute

75 41 175 70
4B 29 AF 46
Seems BE (overflow add to left byte)
1261023046

# Workflows

## Disarmed

- PartitionStatus &{Req:{Partitions:[01 00]} BytesOfStatus:3 Statuses:[02 00 00]}

_Note: need to request status, startup server notification always send status [00 00 00] (even if partitions set to [01 00])_

## Arming

- NOTIFICATION ExitDelayNotification Data:[1 1 128 0]
- NOTIFICATION ArmingDisarmingNotification Data:[0 2 1 0]
- PartitionStatus &{Req:{Partitions:[01 00]} BytesOfStatus:3 Statuses:[05 00 00]}

## Zone status change

- NOTIFICATION ZoneStatusChangeNotification Data:[0 7 1]
- NOTIFICATION ZoneStatusChangeNotification Data:[0 7 0]

package io.github.foidslayer1337.aegis.companion;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Collections;
import java.util.List;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

final class Reports {
    static final int MAX_BYTES = 256 * 1024;
    private static final long MAX_EPOCH = 4_102_531_200_000L;
    private static final Set<String> CHECKS = new HashSet<>(Arrays.asList("standard","defender","domain",
        "private","public","aslr","symlinks","hardlinks","selinux","secureboot"));

    interface Report {}
    record Bin(long start, long end, int offset, int samples, long observed, Long rx,
        Long tx, Double cpu, Double ram, Double gpu, Long tcp) {}
    record AuditRow(String id, Integer value, int expected) {}
    record Activity(List<Bin> rows) implements Report {}
    record Audit(long at, List<AuditRow> rows) implements Report {}

    private Reports() {}

    static Report read(InputStream input) throws IOException, JSONException {
        try (input) {
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            byte[] buffer = new byte[8192];
            int read;
            while ((read = input.read(buffer)) != -1) {
                if (read > MAX_BYTES - bytes.size()) throw new IOException("size");
                bytes.write(buffer,0,read);
            }
            return parse(bytes.toString(StandardCharsets.UTF_8.name()));
        }
    }

    private static long integer(JSONObject object, String key, long min, long max) throws JSONException {
        Object raw = object.get(key);
        if (!(raw instanceof Number)) throw new JSONException(key);
        Number number = (Number) raw;
        long value = number.longValue();
        if (number.doubleValue() != (double) value || value < min || value > max)
            throw new JSONException(key);
        return value;
    }

    private static Long optionalInt(JSONObject object, String key) throws JSONException {
        return object.isNull(key) ? null : integer(object,key,0,Long.MAX_VALUE);
    }

    private static Double percent(JSONObject object, String key) throws JSONException {
        if (object.isNull(key)) return null;
        Object raw = object.get(key);
        if (!(raw instanceof Number)) throw new JSONException(key);
        double value = ((Number)raw).doubleValue();
        if (!Double.isFinite(value) || value < 0 || value > 100) throw new JSONException(key);
        return value;
    }

    // The exported schemas have at most four nested containers.
    // Bound nesting before passing external data to Android's recursive JSON parser.
    private static void structure(String text) throws JSONException {
        if(text.length()>MAX_BYTES)throw new JSONException("size");
        int depth=0;
        boolean quoted=false,escaped=false;
        for(int i=0;i<text.length();i++){
            char current=text.charAt(i);
            if(quoted){
                if(escaped)escaped=false;
                else if(current=='\\')escaped=true;
                else if(current=='"')quoted=false;
            }else if(current=='"')quoted=true;
            else if(current=='{'||current=='['){
                if(++depth>16)throw new JSONException("depth");
            }else if(current=='}'||current==']'){
                if(--depth<0)throw new JSONException("structure");
            }
        }
        if(depth!=0||quoted)throw new JSONException("structure");
    }

    static Report parse(String text) throws JSONException {
        structure(text);
        JSONObject file = new JSONObject(text);
        return switch (file.getString("schema")) {
            case "aegis.aggregate.v1" -> activity(file.getJSONArray("periods"));
            case "aegis.audit.v1" -> audit(integer(file,"at",0,MAX_EPOCH),file.getJSONArray("checks"));
            default -> throw new JSONException("schema");
        };
    }

    private static Report activity(JSONArray rows) throws JSONException {
        if (rows.length() < 1 || rows.length() > 31) throw new JSONException("periods");
        List<Bin> bins = new ArrayList<>();
        long previous = -1;
        for (int i=0; i<rows.length(); i++) {
            JSONObject row = rows.getJSONObject(i);
            JSONObject slot = row.getJSONObject("slot");
            long start = integer(slot,"start",0,MAX_EPOCH);
            long end = integer(slot,"end",start+1,MAX_EPOCH);
            if (end-start > 90_000_000L || (i>0 && start!=previous)) throw new JSONException("slot");
            previous = end;
            bins.add(new Bin(start,end,(int)integer(slot,"offset",-840,840),
                (int)integer(row,"count",0,2000),integer(row,"observed_ms",0,91_000_000L),
                optionalInt(row,"rx"),optionalInt(row,"tx"),
                percent(row,"cpu"),percent(row,"ram"),percent(row,"gpu"),optionalInt(row,"tcp_peak")));
        }
        return new Activity(Collections.unmodifiableList(bins));
    }

    private static Report audit(long at, JSONArray rows) throws JSONException {
        if (rows.length() < 1 || rows.length() > CHECKS.size()) throw new JSONException("checks");
        List<AuditRow> checks = new ArrayList<>();
        Set<String> seen = new java.util.HashSet<>();
        for (int i=0; i<rows.length(); i++) {
            JSONObject row = rows.getJSONObject(i);
            String key = row.getString("id");
            if (!CHECKS.contains(key) || !seen.add(key)) throw new JSONException("check");
            int expected = (int)integer(row,"expected",1,2);
            if (expected != (key.equals("aslr") ? 2 : 1)) throw new JSONException("expected");
            Integer value = row.isNull("value") ? null : (int)integer(row,"value",0,expected);
            checks.add(new AuditRow(key,value,expected));
        }
        return new Audit(at,Collections.unmodifiableList(checks));
    }
}

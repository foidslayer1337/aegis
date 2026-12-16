package io.github.foidslayer1337.aegis.companion;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Intent;
import android.os.Bundle;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;

public final class ReportInstrumentation extends Instrumentation {
    @Override public void onCreate(Bundle args) {
        super.onCreate(args);
        start();
    }

    @Override public void onStart() {
        Bundle result=new Bundle();
        try {
            checkReports();
            Activity activity = startActivitySync(new Intent(getTargetContext(),ReportActivity.class)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
            if (activity.isFinishing()) throw new IllegalStateException("Companion did not start");
            runOnMainSync(activity::finish);
            result.putString("stream","AEGIS: aggregate and audit parsers, file bounds and Android launch passed\n");
            finish(Activity.RESULT_OK,result);
        } catch (Exception e) {
            result.putString("stream","AEGIS test failure: "+e.getMessage()+"\n");
            finish(Activity.RESULT_CANCELED,result);
        }
    }

    private void checkReports() throws Exception {
        String aggregate="{\"schema\":\"aegis.aggregate.v1\",\"periods\":[{"
            +"\"slot\":{\"start\":1700000000000,\"end\":1700003600000,\"offset\":60},"
            +"\"count\":1,\"observed_ms\":1800,\"rx\":111,\"tx\":null,\"cpu\":14.0,\"ram\":34.1,"
            +"\"gpu\":null,\"tcp_peak\":2}]}";
        Reports.Report first=Reports.read(new ByteArrayInputStream(aggregate.getBytes(StandardCharsets.UTF_8)));
        if (!(first instanceof Reports.Activity) || ((Reports.Activity)first).rows().get(0).rx()!=111L)
            throw new IllegalStateException("aggregate");
        String audit="{\"schema\":\"aegis.audit.v1\",\"at\":1700000000000,"
            +"\"checks\":[{\"id\":\"secureboot\",\"value\":null,\"expected\":1}]}";
        Reports.Report second=Reports.parse(audit);
        if (!(second instanceof Reports.Audit) || ((Reports.Audit)second).rows().get(0).value()!=null)
            throw new IllegalStateException("audit");
        expectInvalid(aggregate.replace("\"count\":1","\"count\":-1"));
        expectInvalid(audit.replace("secureboot","fake"));
        expectInvalid("[]");
        String nested="{}";
        for(int i=0;i<30;i++)nested="["+nested+"]";
        expectInvalid(nested);
        try {
            Reports.read(new ByteArrayInputStream(new byte[Reports.MAX_BYTES+1]));
            throw new IllegalStateException("size limit");
        } catch(java.io.IOException expected) {
            if(!"size".equals(expected.getMessage())) throw expected;
        }
    }

    private void expectInvalid(String raw) throws Exception {
        try {
            Reports.parse(raw);
            throw new IllegalStateException("invalid report accepted");
        } catch(org.json.JSONException expected) { }
    }
}

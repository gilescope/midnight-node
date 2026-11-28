use crate::jsp_idx;
use crate::parser::model::{FilterExpression, FilterSign, JsonPath};
use crate::path::json::*;
use crate::path::top::ObjectField;
use crate::path::{json_path_instance, process_operand, JsonPathValue, Path, PathInstance};
use crate::JsonPathValue::{NoValue, Slice};
use serde_json::value::Value::Array;
use serde_json::Value;

/// process the slice like [start:end:step]
#[derive(Debug)]
pub(crate) struct ArraySlice {
    start_index: i32,
    end_index: i32,
    step: usize,
}

impl ArraySlice {
    pub(crate) fn new(start_index: i32, end_index: i32, step: usize) -> ArraySlice { unreachable!() 





}

    fn end(&self, len: i32) -> Option<usize> { unreachable!() 











}

    fn start(&self, len: i32) -> Option<usize> { unreachable!() 











}

    fn process<'a, T>(&self, elements: &'a [T]) -> Vec<(&'a T, usize)> { unreachable!() 


















}
}

impl<'a> Path<'a> for ArraySlice {
    type Data = Value;

    fn find(&self, input: JsonPathValue<'a, Self::Data>) -> Vec<JsonPathValue<'a, Self::Data>> { unreachable!() 













}
}

/// process the simple index like [index]
pub(crate) struct ArrayIndex {
    index: usize,
}

impl ArrayIndex {
    pub(crate) fn new(index: usize) -> Self { unreachable!() 

}
}

impl<'a> Path<'a> for ArrayIndex {
    type Data = Value;

    fn find(&self, input: JsonPathValue<'a, Self::Data>) -> Vec<JsonPathValue<'a, Self::Data>> { unreachable!() 






}
}

/// process @ element
pub(crate) struct Current<'a> {
    tail: Option<PathInstance<'a>>,
}

impl<'a> Current<'a> {
    pub(crate) fn from(jp: &'a JsonPath, root: &'a Value) -> Self { unreachable!() 




}
    pub(crate) fn new(tail: PathInstance<'a>) -> Self { unreachable!() 

}
    pub(crate) fn none() -> Self { unreachable!() 

}
}

impl<'a> Path<'a> for Current<'a> {
    type Data = Value;

    fn find(&self, input: JsonPathValue<'a, Self::Data>) -> Vec<JsonPathValue<'a, Self::Data>> { unreachable!() 




}
}

/// the list of indexes like [1,2,3]
pub(crate) struct UnionIndex<'a> {
    indexes: Vec<PathInstance<'a>>,
}

impl<'a> UnionIndex<'a> {
    pub fn from_indexes(elems: &'a [Value]) -> Self { unreachable!() 







}
    pub fn from_keys(elems: &'a [String]) -> Self { unreachable!() 







}

    pub fn new(indexes: Vec<PathInstance<'a>>) -> Self { unreachable!() 

}
}

impl<'a> Path<'a> for UnionIndex<'a> {
    type Data = Value;

    fn find(&self, input: JsonPathValue<'a, Self::Data>) -> Vec<JsonPathValue<'a, Self::Data>> { unreachable!() 




}
}

/// process filter element like [?(op sign op)]
pub enum FilterPath<'a> {
    Filter {
        left: PathInstance<'a>,
        right: PathInstance<'a>,
        op: &'a FilterSign,
    },
    Or {
        left: PathInstance<'a>,
        right: PathInstance<'a>,
    },
    And {
        left: PathInstance<'a>,
        right: PathInstance<'a>,
    },
    Not {
        exp: PathInstance<'a>,
    },
}

impl<'a> FilterPath<'a> {
    pub(crate) fn new(expr: &'a FilterExpression, root: &'a Value) -> Self { unreachable!() 


















}
    fn compound(
        one: &'a FilterSign,
        two: &'a FilterSign,
        left: Vec<JsonPathValue<Value>>,
        right: Vec<JsonPathValue<Value>>,
    ) -> bool { unreachable!() 


}
    fn process_atom(
        op: &'a FilterSign,
        left: Vec<JsonPathValue<Value>>,
        right: Vec<JsonPathValue<Value>>,
    ) -> bool { unreachable!() 












































}

    fn process(&self, curr_el: &'a Value) -> bool { unreachable!() 

























}
}

impl<'a> Path<'a> for FilterPath<'a> {
    type Data = Value;

    fn find(&self, input: JsonPathValue<'a, Self::Data>) -> Vec<JsonPathValue<'a, Self::Data>> { unreachable!() 






















}
}

#[cfg(test)]
mod tests {
    use crate::parser::model::{FilterExpression, FilterSign, JsonPath, JsonPathIndex, Operand};
    use crate::path::index::{ArrayIndex, ArraySlice};
    use crate::path::JsonPathValue;
    use crate::path::{json_path_instance, Path};
    use crate::JsonPathValue::NoValue;
    use crate::{chain, filter, idx, jp_v, op, path};
    use serde_json::json;

    #[test]
    fn array_slice_end_start_test() {
        let array = [0, 1, 2, 3, 4, 5];
        let len = array.len() as i32;
        let mut slice = ArraySlice::new(0, 0, 0);

        assert_eq!(slice.start(len).unwrap(), 0);
        slice.start_index = 1;

        assert_eq!(slice.start(len).unwrap(), 1);

        slice.start_index = 2;
        assert_eq!(slice.start(len).unwrap(), 2);

        slice.start_index = 5;
        assert_eq!(slice.start(len).unwrap(), 5);

        slice.start_index = 7;
        assert_eq!(slice.start(len), None);

        slice.start_index = -1;
        assert_eq!(slice.start(len).unwrap(), 5);

        slice.start_index = -5;
        assert_eq!(slice.start(len).unwrap(), 1);

        slice.end_index = 0;
        assert_eq!(slice.end(len).unwrap(), 0);

        slice.end_index = 5;
        assert_eq!(slice.end(len).unwrap(), 5);

        slice.end_index = -1;
        assert_eq!(slice.end(len).unwrap(), 5);

        slice.end_index = -5;
        assert_eq!(slice.end(len).unwrap(), 1);
    }

    #[test]
    fn slice_test() {
        let array = json!([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

        let mut slice = ArraySlice::new(0, 6, 2);
        let j1 = json!(0);
        let j2 = json!(2);
        let j4 = json!(4);
        assert_eq!(
            slice.find(JsonPathValue::new_slice(&array, "a".to_string())),
            jp_v![&j1;"a[0]", &j2;"a[2]", &j4;"a[4]"]
        );

        slice.step = 3;
        let j0 = json!(0);
        let j3 = json!(3);
        assert_eq!(slice.find(jp_v!(&array)), jp_v![&j0;"[0]", &j3;"[3]"]);

        slice.start_index = -1;
        slice.end_index = 1;

        assert_eq!(
            slice.find(JsonPathValue::new_slice(&array, "a".to_string())),
            vec![NoValue]
        );

        slice.start_index = -10;
        slice.end_index = 10;

        let j1 = json!(1);
        let j4 = json!(4);
        let j7 = json!(7);

        assert_eq!(
            slice.find(JsonPathValue::new_slice(&array, "a".to_string())),
            jp_v![&j1;"a[1]", &j4;"a[4]", &j7;"a[7]"]
        );
    }

    #[test]
    fn index_test() {
        let array = json!([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

        let mut index = ArrayIndex::new(0);
        let j0 = json!(0);
        let j10 = json!(10);
        assert_eq!(
            index.find(JsonPathValue::new_slice(&array, "a".to_string())),
            jp_v![&j0;"a[0]",]
        );
        index.index = 10;
        assert_eq!(
            index.find(JsonPathValue::new_slice(&array, "a".to_string())),
            jp_v![&j10;"a[10]",]
        );
        index.index = 100;
        assert_eq!(
            index.find(JsonPathValue::new_slice(&array, "a".to_string())),
            vec![NoValue]
        );
    }

    #[test]
    fn current_test() {
        let json = json!(
        {
            "object":{
                "field_1":[1,2,3],
                "field_2":42,
                "field_3":{"a":"b"}

            }
        });

        let chain = chain!(path!($), path!("object"), path!(@));

        let path_inst = json_path_instance(&chain, &json);
        let res = json!({
            "field_1":[1,2,3],
            "field_2":42,
            "field_3":{"a":"b"}
        });

        let expected_res = jp_v!(&res;"$.['object']",);
        assert_eq!(path_inst.find(jp_v!(&json)), expected_res);

        let cur = path!(@,path!("field_3"),path!("a"));
        let chain = chain!(path!($), path!("object"), cur);

        let path_inst = json_path_instance(&chain, &json);
        let res1 = json!("b");

        let expected_res = vec![JsonPathValue::new_slice(
            &res1,
            "$.['object'].['field_3'].['a']".to_string(),
        )];
        assert_eq!(path_inst.find(jp_v!(&json)), expected_res);
    }

    #[test]
    fn filter_exist_test() {
        let json = json!({
            "threshold" : 3,
            "key":[{"field":[1,2,3,4,5],"field1":[7]},{"field":42}],
        });

        let index = path!(idx!(?filter!(op!(path!(@, path!("field"))), "exists", op!())));
        let chain = chain!(path!($), path!("key"), index, path!("field"));

        let path_inst = json_path_instance(&chain, &json);

        let exp1 = json!([1, 2, 3, 4, 5]);
        let exp2 = json!(42);
        let expected_res = jp_v!(&exp1;"$.['key'][0].['field']",&exp2;"$.['key'][1].['field']");
        assert_eq!(path_inst.find(jp_v!(&json)), expected_res)
    }

    #[test]
    fn filter_gr_test() {
        let json = json!({
            "threshold" : 4,
            "key":[
                {"field":1},
                {"field":10},
                {"field":4},
                {"field":5},
                {"field":1},
            ]
        });
        let _exp1 = json!( {"field":10});
        let _exp2 = json!( {"field":5});
        let exp3 = json!( {"field":4});
        let exp4 = json!( {"field":1});

        let index = path!(
            idx!(?filter!(op!(path!(@, path!("field"))), ">", op!(chain!(path!($), path!("threshold")))))
        );

        let chain = chain!(path!($), path!("key"), index);

        let path_inst = json_path_instance(&chain, &json);

        let exp1 = json!( {"field":10});
        let exp2 = json!( {"field":5});
        let expected_res = jp_v![&exp1;"$.['key'][1]", &exp2;"$.['key'][3]"];
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            expected_res
        );
        let expected_res = jp_v![&exp1;"$.['key'][1]", &exp2;"$.['key'][3]"];
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            expected_res
        );

        let index = path!(
            idx!(?filter!(op!(path!(@, path!("field"))), ">=", op!(chain!(path!($), path!("threshold")))))
        );
        let chain = chain!(path!($), path!("key"), index);
        let path_inst = json_path_instance(&chain, &json);
        let expected_res = jp_v![
            &exp1;"$.['key'][1]", &exp3;"$.['key'][2]", &exp2;"$.['key'][3]"];
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            expected_res
        );

        let index = path!(
            idx!(?filter!(op!(path!(@, path!("field"))), "<", op!(chain!(path!($), path!("threshold")))))
        );
        let chain = chain!(path!($), path!("key"), index);
        let path_inst = json_path_instance(&chain, &json);
        let expected_res = jp_v![&exp4;"$.['key'][0]", &exp4;"$.['key'][4]"];
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            expected_res
        );

        let index = path!(
            idx!(?filter!(op!(path!(@, path!("field"))), "<=", op!(chain!(path!($), path!("threshold")))))
        );
        let chain = chain!(path!($), path!("key"), index);
        let path_inst = json_path_instance(&chain, &json);
        let expected_res = jp_v![
            &exp4;"$.['key'][0]", 
            &exp3;"$.['key'][2]", 
            &exp4;"$.['key'][4]"];
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            expected_res
        );
    }

    #[test]
    fn filter_regex_test() {
        let json = json!({
            "key":[
                {"field":"a11#"},
                {"field":"a1#1"},
                {"field":"a#11"},
                {"field":"#a11"},
            ]
        });

        let index = idx!(?filter!(op!(path!(@,path!("field"))),"~=", op!("[a-zA-Z]+[0-9]#[0-9]+")));
        let chain = chain!(path!($), path!("key"), path!(index));

        let path_inst = json_path_instance(&chain, &json);

        let exp2 = json!( {"field":"a1#1"});
        let expected_res = jp_v![&exp2;"$.['key'][1]",];
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            expected_res
        )
    }

    #[test]
    fn filter_any_of_test() {
        let json = json!({
            "key":[
                {"field":"a11#"},
                {"field":"a1#1"},
                {"field":"a#11"},
                {"field":"#a11"},
            ]
        });

        let index = idx!(?filter!(
            op!(path!(@,path!("field"))),
            "anyOf",
            op!(s ["a11#","aaa","111"])
        ));

        let chain = chain!(path!($), JsonPath::Field(String::from("key")), path!(index));

        let path_inst = json_path_instance(&chain, &json);

        let exp2 = json!( {"field":"a11#"});
        let expected_res = jp_v![&exp2;"$.['key'][0]",];
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            expected_res
        )
    }

    #[test]
    fn size_test() {
        let json = json!({
            "key":[
                {"field":"aaaa"},
                {"field":"bbb"},
                {"field":"cc"},
                {"field":"dddd"},
                {"field":[1,1,1,1]},
            ]
        });

        let index = idx!(?filter!(op!(path!(@, path!("field"))),"size",op!(4)));
        let chain = chain!(path!($), path!("key"), path!(index));
        let path_inst = json_path_instance(&chain, &json);

        let f1 = json!( {"field":"aaaa"});
        let f2 = json!( {"field":"dddd"});
        let f3 = json!( {"field":[1,1,1,1]});

        let expected_res = jp_v![&f1;"$.['key'][0]", &f2;"$.['key'][3]", &f3;"$.['key'][4]"];
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            expected_res
        )
    }

    #[test]
    fn nested_filter_test() {
        let json = json!({
            "obj":{
                "id":1,
                "not_id": 2,
                "more_then_id" :3
            }
        });
        let index = idx!(?filter!(
            op!(path!(@,path!("not_id"))), "==",op!(2)
        ));
        let chain = chain!(path!($), path!("obj"), path!(index));
        let path_inst = json_path_instance(&chain, &json);
        let js = json!({
            "id":1,
            "not_id": 2,
            "more_then_id" :3
        });
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            jp_v![&js;"$.['obj']",]
        )
    }

    #[test]
    fn or_arr_test() {
        let json = json!({
            "key":[
                {"city":"London","capital":true, "size": "big"},
                {"city":"Berlin","capital":true,"size": "big"},
                {"city":"Tokyo","capital":true,"size": "big"},
                {"city":"Moscow","capital":true,"size": "big"},
                {"city":"Athlon","capital":false,"size": "small"},
                {"city":"Dortmund","capital":false,"size": "big"},
                {"city":"Dublin","capital":true,"size": "small"},
            ]
        });
        let index = idx!(?filter!(
            filter!(op!(path!(@,path!("capital"))), "==", op!(false)),
            ||,
            filter!(op!(path!(@,path!("size"))), "==", op!("small"))
        )
        );
        let chain = chain!(path!($), path!("key"), path!(index), path!("city"));
        let path_inst = json_path_instance(&chain, &json);
        let a = json!("Athlon");
        let d = json!("Dortmund");
        let dd = json!("Dublin");
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            jp_v![
                &a;"$.['key'][4].['city']",
                &d;"$.['key'][5].['city']",
                &dd;"$.['key'][6].['city']"]
        )
    }

    #[test]
    fn or_obj_test() {
        let json = json!({
            "key":{
             "id":1,
             "name":"a",
             "another":"b"
            }
        });
        let index = idx!(?filter!(
            filter!(op!(path!(@,path!("name"))), "==", op!("a")),
            ||,
            filter!(op!(path!(@,path!("another"))), "==", op!("b"))
        )
        );
        let chain = chain!(path!($), path!("key"), path!(index), path!("id"));
        let path_inst = json_path_instance(&chain, &json);
        let j1 = json!(1);
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            jp_v![&j1;"$.['key'].['id']",]
        )
    }

    #[test]
    fn or_obj_2_test() {
        let json = json!({
            "key":{
             "id":1,
             "name":"a",
             "another":"d"
            }
        });
        let index = idx!(?filter!(
            filter!(op!(path!(@,path!("name"))), "==", op!("c")),
            ||,
            filter!(op!(path!(@,path!("another"))), "==", op!("d"))
        )
        );
        let chain = chain!(path!($), path!("key"), path!(index), path!("id"));
        let path_inst = json_path_instance(&chain, &json);
        let j1 = json!(1);
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            jp_v![&j1;"$.['key'].['id']",]
        )
    }

    #[test]
    fn and_arr_test() {
        let json = json!({
            "key":[
                {"city":"London","capital":true, "size": "big"},
                {"city":"Berlin","capital":true,"size": "big"},
                {"city":"Tokyo","capital":true,"size": "big"},
                {"city":"Moscow","capital":true,"size": "big"},
                {"city":"Athlon","capital":false,"size": "small"},
                {"city":"Dortmund","capital":false,"size": "big"},
                {"city":"Dublin","capital":true,"size": "small"},
            ]
        });
        let index = idx!(?filter!(
            filter!(op!(path!(@,path!("capital"))), "==", op!(false)),
            &&,
            filter!(op!(path!(@,path!("size"))), "==", op!("small"))
        )
        );
        let chain = chain!(path!($), path!("key"), path!(index), path!("city"));
        let path_inst = json_path_instance(&chain, &json);
        let a = json!("Athlon");
        let value = jp_v!( &a;"$.['key'][4].['city']",);
        assert_eq!(path_inst.find(JsonPathValue::from_root(&json)), value)
    }

    #[test]
    fn and_obj_test() {
        let json = json!({
            "key":{
             "id":1,
             "name":"a",
             "another":"b"
            }
        });
        let index = idx!(?filter!(
            filter!(op!(path!(@,path!("name"))), "==", op!("a")),
            &&,
            filter!(op!(path!(@,path!("another"))), "==", op!("b"))
        )
        );
        let chain = chain!(path!($), path!("key"), path!(index), path!("id"));
        let path_inst = json_path_instance(&chain, &json);
        let j1 = json!(1);
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            jp_v![&j1; "$.['key'].['id']",]
        )
    }

    #[test]
    fn and_obj_2_test() {
        let json = json!({
            "key":{
             "id":1,
             "name":"a",
             "another":"d"
            }
        });
        let index = idx!(?filter!(
            filter!(op!(path!(@,path!("name"))), "==", op!("c")),
            &&,
            filter!(op!(path!(@,path!("another"))), "==", op!("d"))
        )
        );
        let chain = chain!(path!($), path!("key"), path!(index), path!("id"));
        let path_inst = json_path_instance(&chain, &json);
        assert_eq!(
            path_inst.find(JsonPathValue::from_root(&json)),
            vec![NoValue]
        )
    }
}
